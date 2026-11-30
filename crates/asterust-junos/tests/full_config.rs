use asterust::device::Device;
use asterust_junos::JunosDevice;

// Written from JunOS hierarchy knowledge, not adapted from documentation; see the crate README "Sources".
const CONFIG: &str = r#"
system {
    host-name pe1;
    domain-name example.net;
    time-zone UTC;
    root-authentication {
        encrypted-password "$6$salt$hash";
    }
    name-server {
        192.0.2.53;
    }
    ntp {
        server 192.0.2.10 prefer;
    }
    syslog {
        host 192.0.2.5 {
            any notice;
        }
    }
    login {
        user admin {
            class super-user;
        }
    }
    services {
        ssh {
            root-login deny;
        }
    }
}
interfaces {
    ge-0/0/0 {
        description "to p1";
        unit 0 {
            family inet {
                address 10.0.1.1/30;
            }
            family iso;
        }
    }
    lo0 {
        unit 0 {
            family inet {
                address 10.255.0.1/32;
            }
            family iso {
                address 49.0001.0100.2550.0001.00;
            }
        }
    }
}
routing-options {
    router-id 10.255.0.1;
    autonomous-system 65000;
}
protocols {
    isis {
        interface ge-0/0/0.0 {
            point-to-point;
        }
        interface lo0.0 {
            passive;
        }
    }
    ospf {
        area 0.0.0.0 {
            interface ge-0/0/0.0;
        }
    }
    bgp {
        group IBGP {
            type internal;
            local-address 10.255.0.1;
            neighbor 10.255.0.2;
        }
    }
}
routing-instances {
    CUSTOMER-A {
        instance-type vrf;
        route-distinguisher 65000:1;
        vrf-target target:65000:1;
    }
}
policy-options {
    policy-statement EXPORT-LOOPBACK {
        from protocol direct;
        then accept;
    }
    community EDGE members 65000:100;
}
firewall {
    family inet {
        filter PROTECT-RE {
            term SSH {
                from destination-port ssh;
                then accept;
            }
        }
    }
}
class-of-service {
    forwarding-classes {
        queue 0 best-effort;
    }
    scheduler-maps {
        EDGE {
            forwarding-class best-effort scheduler BE;
        }
    }
}
"#;

#[test]
fn extracts_every_supported_view_from_one_config() {
    let device = JunosDevice::parse(CONFIG);

    assert_eq!(device.interfaces.len(), 2);
    assert_eq!(
        device.routing_options.unwrap().autonomous_system.as_deref(),
        Some("65000")
    );
    assert_eq!(device.protocols.isis.unwrap().interfaces.len(), 2);
    assert_eq!(device.protocols.ospf.unwrap().areas[0].id, "0.0.0.0");
    assert_eq!(
        device.protocols.bgp.unwrap().groups[0].neighbors[0].address,
        "10.255.0.2"
    );
    assert!(device.routing_instances[0].is_vrf());
    let policies = device.policy_options.unwrap();
    assert_eq!(policies.policy_statements[0].name, "EXPORT-LOOPBACK");
    assert_eq!(policies.communities[0].members, ["65000:100"]);
    assert_eq!(device.firewall.unwrap().filters[0].name, "PROTECT-RE");
    let cos = device.class_of_service.unwrap();
    assert_eq!(cos.forwarding_classes[0].name, "best-effort");
    assert_eq!(cos.scheduler_maps[0].entries[0].scheduler.as_deref(), Some("BE"));
    let system = device.system.unwrap();
    assert_eq!(system.host_name.as_deref(), Some("pe1"));
    assert_eq!(system.domain_name.as_deref(), Some("example.net"));
    assert_eq!(system.time_zone.as_deref(), Some("UTC"));
    assert_eq!(system.root_authentication.unwrap().methods, ["encrypted-password"]);
    assert_eq!(system.name_servers[0].address, "192.0.2.53");
    assert!(system.ntp.unwrap().servers[0].prefer);
    assert_eq!(system.syslog.unwrap().hosts[0].address, "192.0.2.5");
    assert_eq!(system.login.unwrap().users[0].name, "admin");
    let ssh = system.services.unwrap().ssh.unwrap();
    assert_eq!(ssh.root_login.as_deref(), Some("deny"));
}

#[test]
fn usable_through_the_device_trait() {
    fn block_count<D: Device>(text: &str) -> usize {
        D::parse(text).config().get_block_count()
    }
    assert_eq!(block_count::<JunosDevice>(CONFIG), 8);
}
