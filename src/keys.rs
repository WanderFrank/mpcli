use crossterm::event::{KeyCode, KeyEvent};

/// Map a char typed under Russian ЙЦУКЕН to the Latin command on the same physical key.
fn ru_cmd_latin(c: char) -> char {
    match c {
        'й' | 'Й' => 'q',
        'к' | 'К' => 'r',
        'е' | 'Е' => 't',
        'н' => 'y',
        'Н' => 'Y',
        'г' | 'Г' => 'u',
        'щ' | 'Щ' => 'o',
        'ф' | 'Ф' => 'a',
        'в' | 'В' => 'd',
        'а' | 'А' => 'f',
        'о' | 'О' => 'j',
        'л' | 'Л' => 'k',
        'д' => 'l',
        'Д' => 'L',
        'м' | 'М' => 'v',
        'с' | 'С' => 'c',
        'ы' | 'Ы' => 's',
        'т' => 'n',
        'Т' => 'N',
        // Physical `/` key produces `.` in Russian layout.
        '.' => '/',
        other => other,
    }
}

/// Remap command keys so the same physical keys work on a Russian layout.
/// Do not use while typing free text (login fields, search query).
pub fn map_cmd_key(mut key: KeyEvent) -> KeyEvent {
    if let KeyCode::Char(c) = key.code {
        let mapped = ru_cmd_latin(c);
        if mapped != c {
            key.code = KeyCode::Char(mapped);
        }
    }
    key
}
