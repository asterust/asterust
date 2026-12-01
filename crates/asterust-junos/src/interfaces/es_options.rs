//! `es-options`
//! `interfaces { <name> { es-options { backup-interface <name>; } } }`.
//!
//! # See also
//!
//! - [es-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/es-options-edit-interfaces.html)
//! - [backup-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/backup-interface-edit-interfaces.html)

use crate::arg_of;
use asterust::config::ConfigLine;

/// The `es-options` of an interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EsOptions {
    pub backup_interface: Option<String>,
}

pub(super) fn parse_es_options(options: &ConfigLine) -> EsOptions {
    EsOptions {
        backup_interface: arg_of(options, "backup-interface").map(str::to_string),
    }
}
