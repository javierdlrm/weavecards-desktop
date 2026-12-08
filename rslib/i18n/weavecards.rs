// Copyright: Ankitects Pty Ltd and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! WeaveCards: show the app's name in translated strings.
//!
//! Applied at build time to every .ftl file of every language, before the
//! strings are embedded, so Rust, Python (via the backend) and the web pages
//! all see the same text. The translation files themselves stay untouched,
//! which keeps upstream merges clean.
//!
//! "Anki" as a standalone word becomes "WeaveCards". Not affected: other words
//! that start with Anki (AnkiWeb, AnkiDroid, AnkiMobile, AnkiHub), comments,
//! and the messages in [KEEP_ANKI], which name the Anki ecosystem rather than
//! this app.

/// Messages that must keep saying "Anki": shared file formats, add-on
/// compatibility, version history, other Anki clients, and the About text that
/// credits Anki.
const KEEP_ANKI: &[&str] = &[
    // File formats every Anki client reads and writes
    "exporting-anki-20-deck",
    "exporting-anki-collection-package",
    "exporting-anki-deck-package",
    "exporting-support-older-anki-versions",
    "importing-anki-files-are-from-a-very",
    "importing-packaged-anki-deckcollection-apkg-colpkg-zip",
    // Add-ons come from AnkiWeb and target Anki versions
    "addons-install-anki-addon",
    "addons-packaged-anki-addon",
    "addons-important-as-addons-are-programs-downloaded",
    "addons-invalid-code-or-addon-not-available",
    "addons-this-addon-is-not-compatible-with",
    "addons-failed-to-load2",
    // Version history and other Anki clients
    "deck-config-description-new-handling",
    "deck-config-description-new-handling-hint",
    "deck-config-fsrs-tooltip",
    "deck-config-fsrs-on-all-clients",
    "scheduling-update-soon",
    "sync-conflict",
    "qt-misc-anki-updatedanki-has-been-released",
    // Crediting Anki (About dialog) and supporting the upstream project
    "about-anki-is-a-friendly-intelligent-spaced",
    "about-anki-is-licensed-under-the-agpl3",
    "qt-accel-support-anki",
    // Our own attribution line (ftl/qt/weavecards.ftl)
    "weavecards-about-based-on-anki",
];

const FROM: &str = "Anki";
const TO: &str = "WeaveCards";

/// Rename the app in the messages of one .ftl file.
pub fn rebrand(ftl: &str) -> String {
    let mut out = String::with_capacity(ftl.len() + 256);
    let mut current: Option<&str> = None;
    for line in ftl.split_inclusive('\n') {
        if line.starts_with('#') {
            current = None;
        } else if let Some(id) = message_id(line) {
            current = Some(id);
        }
        match current {
            Some(id) if !KEEP_ANKI.contains(&id) => out.push_str(&replace_word(line)),
            _ => out.push_str(line),
        }
    }
    out
}

/// The id of a message or term defined on this line (`id = value`), if any.
fn message_id(line: &str) -> Option<&str> {
    let first = line.chars().next()?;
    if !(first.is_ascii_alphabetic() || first == '-') {
        return None;
    }
    let (id, _) = line.split_once('=')?;
    let id = id.trim_end();
    id.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        .then_some(id)
}

/// Replace "Anki" when it is a word of its own. ASCII letters and digits next
/// to it mean it is part of a longer word (AnkiWeb); other scripts are fine
/// (Japanese "Ankiの" is still the app name). English "Anki's" becomes
/// "WeaveCards'".
fn replace_word(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len() + 16);
    let mut i = 0;
    while i < line.len() {
        if line[i..].starts_with(FROM) {
            let end = i + FROM.len();
            let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
            let after_ok = end == line.len() || !is_word_byte(bytes[end]);
            if before_ok && after_ok {
                out.push_str(TO);
                if line[end..].starts_with("'s") || line[end..].starts_with("’s") {
                    let quote = if line[end..].starts_with('\'') {
                        "'"
                    } else {
                        "’"
                    };
                    out.push_str(quote);
                    i = end + quote.len() + 1;
                } else {
                    i = end;
                }
                continue;
            }
        }
        let ch = line[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
