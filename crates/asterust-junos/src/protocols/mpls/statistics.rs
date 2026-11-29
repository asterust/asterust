//! `statistics`
//! `protocols { mpls { statistics { ... } } }`.
//!
//! # See also
//!
//! - [statistics (Protocols MPLS)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/statistics-edit-protocols-mpls.html)

use crate::{arg_of, child_block, has_leaf, split_name, value_after};
use asterust::config::ConfigLine;

/// The `statistics` block of MPLS.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MplsStatistics {
    /// `auto-bandwidth` is enabled.
    pub auto_bandwidth: bool,
    /// The file name of `file <name> [files <n>] [size <size>] [world-readable | no-world-readable]`.
    pub file: Option<String>,
    pub files: Option<String>,
    pub size: Option<String>,
    /// `Some(true)` for `world-readable`, `Some(false)` for `no-world-readable`.
    pub world_readable: Option<bool>,
    /// Seconds.
    pub interval: Option<String>,
    pub no_transit_statistics: bool,
    pub traffic_class_statistics: bool,
    pub transit_statistics_polling: bool,
    pub statistics_query_batch_size: Option<String>,
}

pub(super) fn parse_statistics(mpls: &ConfigLine) -> Option<MplsStatistics> {
    let statistics = child_block(mpls, "statistics")?;
    let (file, options) = arg_of(statistics, "file")
        .map(|arg| {
            let (name, rest) = split_name(arg);
            (Some(name.to_string()), rest)
        })
        .unwrap_or((None, ""));
    let words: Vec<&str> = options.split_whitespace().collect();
    Some(MplsStatistics {
        auto_bandwidth: has_leaf(statistics, "auto-bandwidth"),
        file,
        files: value_after(&words, "files"),
        size: value_after(&words, "size"),
        world_readable: if words.contains(&"world-readable") {
            Some(true)
        } else if words.contains(&"no-world-readable") {
            Some(false)
        } else {
            None
        },
        interval: arg_of(statistics, "interval").map(str::to_string),
        no_transit_statistics: has_leaf(statistics, "no-transit-statistics"),
        traffic_class_statistics: has_leaf(statistics, "traffic-class-statistics"),
        transit_statistics_polling: has_leaf(statistics, "transit-statistics-polling"),
        statistics_query_batch_size: arg_of(statistics, "statistics-query-batch-size").map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use crate::protocols::mpls::mpls;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax page. See the README "Sources".
    const CONFIG: &str = r#"
protocols {
    mpls {
        statistics {
            auto-bandwidth;
            file mpls.stats size 1m files 5 world-readable;
            interval 60;
            no-transit-statistics;
            traffic-class-statistics;
            transit-statistics-polling;
            statistics-query-batch-size 100;
        }
    }
}
"#;

    #[test]
    fn reads_the_statistics_block() {
        let statistics = mpls(&juniper::parse_braces(CONFIG)).unwrap().statistics.unwrap();
        assert!(statistics.auto_bandwidth);
        assert_eq!(statistics.file.as_deref(), Some("mpls.stats"));
        assert_eq!(statistics.files.as_deref(), Some("5"));
        assert_eq!(statistics.size.as_deref(), Some("1m"));
        assert_eq!(statistics.world_readable, Some(true));
        assert_eq!(statistics.interval.as_deref(), Some("60"));
        assert!(statistics.no_transit_statistics);
        assert!(statistics.traffic_class_statistics);
        assert!(statistics.transit_statistics_polling);
        assert_eq!(statistics.statistics_query_batch_size.as_deref(), Some("100"));
    }

    #[test]
    fn a_bare_statistics_block_has_nothing_set() {
        let statistics = mpls(&juniper::parse_braces(
            "protocols {\n    mpls {\n        statistics;\n    }\n}\n",
        ))
        .unwrap()
        .statistics
        .unwrap();
        assert_eq!(statistics, Default::default());
    }

    #[test]
    fn no_world_readable_is_read() {
        let statistics = mpls(&juniper::parse_braces(
            "protocols {\n    mpls {\n        statistics {\n            file s no-world-readable;\n        }\n    }\n}\n",
        ))
        .unwrap()
        .statistics
        .unwrap();
        assert_eq!(statistics.world_readable, Some(false));
    }
}
