//! `code-point-aliases`
//! `class-of-service { code-point-aliases { <type> { <alias> <bits>; } } }`.
//!
//! # See also
//!
//! - [code-point-aliases](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/code-point-aliases-edit-cos.html)

use crate::{active_children, child_block, split_keyword};
use asterust::config::ConfigLine;

/// An `<alias> <bits>` entry of a `code-point-aliases` type.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CodePointAlias {
    /// `dscp`, `dscp-ipv6`, `exp`, `ieee-802.1`, `ieee-802.1ad` or `inet-precedence`.
    pub kind: String,
    pub name: String,
    /// The bit pattern.
    pub bits: String,
}

pub(super) fn parse_code_point_aliases(cos: &ConfigLine) -> Vec<CodePointAlias> {
    let Some(block) = child_block(cos, "code-point-aliases") else {
        return Vec::new();
    };
    active_children(block)
        .flat_map(|group| {
            let kind = group.text.split_whitespace().next().unwrap_or_default();
            active_children(group).filter_map(move |alias| {
                let (name, bits) = split_keyword(&alias.text);
                (!bits.is_empty()).then(|| CodePointAlias {
                    kind: kind.to_string(),
                    name: name.to_string(),
                    bits: bits.to_string(),
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::class_of_service::class_of_service;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    const EXTRA: &str = r#"
class-of-service {
    code-point-aliases {
        dscp {
            my1 110001;
            ef 101110;
        }
        exp {
            voice 101;
        }
    }
}
"#;

    #[test]
    fn reads_the_aliases_of_each_type() {
        let aliases = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .code_point_aliases;
        assert_eq!(aliases.len(), 3);
        assert_eq!(aliases[0].kind, "dscp");
        assert_eq!(aliases[0].name, "my1");
        assert_eq!(aliases[0].bits, "110001");
        assert_eq!(aliases[1].name, "ef");
        assert_eq!(aliases[2].kind, "exp");
        assert_eq!(aliases[2].bits, "101");
    }

    #[test]
    fn no_aliases_is_empty() {
        let cos = class_of_service(&juniper::parse_braces(
            "class-of-service {\n    code-point-aliases;\n}\n",
        ))
        .unwrap();
        assert!(cos.code_point_aliases.is_empty());
    }
}
