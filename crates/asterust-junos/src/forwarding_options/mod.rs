//! `forwarding-options`
//! `forwarding-options { ... }`.
//!
//! Only `hash-key` and the `analyzer` are extracted so far.
//!
//! # See also
//!
//! - [`[edit forwarding-options]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-forwarding-options.html)

mod hash_key;

pub use hash_key::{HashKey, HashKeyInet, HashKeyInet6, HashKeyMpls, HashKeyMultiservice};

use crate::analyzer::{parse_analyzers, Analyzer};
use crate::{child_block, top_level};
use asterust::config::Config;
use hash_key::parse_hash_key;

/// The `forwarding-options` block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ForwardingOptions {
    pub hash_key: Option<HashKey>,
    /// The port mirroring analyzers of switches with the Enhanced Layer 2 Software.
    pub analyzers: Vec<Analyzer>,
}

/// Returns the top-level `forwarding-options` block, or `None` if it is not configured.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::forwarding_options::forwarding_options;
///
/// let config = juniper::parse_braces(
///     "forwarding-options {\n    hash-key {\n        family mpls {\n            label-1;\n        }\n    }\n}\n",
/// );
/// let mpls = forwarding_options(&config).unwrap().hash_key.unwrap().mpls.unwrap();
/// assert!(mpls.label_1);
/// ```
pub fn forwarding_options(config: &Config) -> Option<ForwardingOptions> {
    let options = top_level(config, "forwarding-options")?;
    Some(ForwardingOptions {
        hash_key: child_block(options, "hash-key").map(parse_hash_key),
        analyzers: parse_analyzers(options),
    })
}
