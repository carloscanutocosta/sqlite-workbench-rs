/// Languages of the interface, saved as BCP 47 tags (ADR 0004).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(from = "String")]
pub enum Language {
    /// Also the fallback for a language the application does not have.
    #[default]
    #[serde(rename = "pt-PT")]
    Pt,
    #[serde(rename = "en-GB")]
    En,
}

/// Matches on the language subtag only, whatever the case or the region, so that
/// `Pt` and `En`, saved by earlier versions, are still read.
impl From<String> for Language {
    fn from(tag: String) -> Self {
        let language = tag.split('-').next().unwrap_or_default();
        if language.eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::default()
        }
    }
}
