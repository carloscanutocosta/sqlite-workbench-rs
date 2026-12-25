use super::T;

/// Pseudolocalised copy of a catalogue: accented, longer and marked at both ends.
/// Text that stays plain on screen is not coming from the catalogue.
#[cfg(any(debug_assertions, test))]
pub fn pseudo(base: &T) -> &'static T {
    Box::leak(Box::new(base.map(|text| pseudo_text(text).leak())))
}

#[cfg(any(debug_assertions, test))]
fn pseudo_text(text: &str) -> String {
    let mut in_parameter = false;
    let accented: String = text
        .chars()
        .map(|c| {
            match c {
                '{' => in_parameter = true,
                '}' => in_parameter = false,
                _ if !in_parameter => return accent(c),
                _ => {}
            }
            c
        })
        .collect();
    let padding = "~".repeat(text.chars().count() * 2 / 5 + 1);
    format!("[!! {accented}{padding} !!]")
}

/// Latin-1 only, so that the default egui fonts can draw every result.
#[cfg(any(debug_assertions, test))]
fn accent(c: char) -> char {
    const PLAIN: &str = "aeiouyAEIOUYcnCN";
    const ACCENTED: &str = "áéíóúýÁÉÍÓÚÝçñÇÑ";
    PLAIN
        .chars()
        .position(|plain| plain == c)
        .and_then(|i| ACCENTED.chars().nth(i))
        .unwrap_or(c)
}
