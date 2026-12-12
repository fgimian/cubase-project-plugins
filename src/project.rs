use std::{collections::HashSet, fmt};

/// Contains information about the Cubase version used to create the project.
#[derive(Debug, Eq, PartialEq, Hash)]
pub struct Metadata {
    /// Application name (this is always "Cubase").
    pub application: String,
    /// Version of Cubase used to create the project.
    pub version: String,
    /// Release date of the Cubase version used.
    pub release_date: String,
    /// System architecture used to create the project.
    pub architecture: String,
}

/// Represent the format of a plugin.
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
pub enum Format {
    /// A VST2 plugin.
    Vst2,
    /// A VST3 plugin.
    Vst3,
}

impl Format {
    /// The hex-encoded prefix "VST" which appears in the GUID of VST 2 plugins.
    const VST2_GUID_PREFIX: &'static str = "565354";

    pub fn from_guid(guid: &str) -> Self {
        if guid.starts_with(Self::VST2_GUID_PREFIX) {
            Self::Vst2
        } else {
            Self::Vst3
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vst2 => write!(f, "VST2"),
            Self::Vst3 => write!(f, "VST3"),
        }
    }
}

/// Represents a plugin within a Cubase project.
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub struct Plugin {
    /// Globally unique identifier for the plugin.
    pub guid: String,
    /// Name of the plugin.
    pub name: String,
    /// Format of the plugin.
    pub format: Format,
}

/// Captures the Cubase version and all plugins used for a Cubase project.
#[derive(Debug, Eq, PartialEq)]
pub struct Project {
    /// Metadata describing the Cubase version used to create the project.
    pub metadata: Metadata,
    /// Plugins used in the project.
    pub plugins: HashSet<Plugin>,
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use similar_asserts::assert_eq;

    use super::*;

    #[rstest]
    #[case::vst2("565354534D44327A6562726132000000", Format::Vst2)]
    #[case::vst3("D39D5B69D6AF42FA12345678534D4432", Format::Vst3)]
    fn test_plugin_format_from_guid(#[case] guid: &str, #[case] expected: Format) {
        assert_eq!(Format::from_guid(guid), expected);
    }
}
