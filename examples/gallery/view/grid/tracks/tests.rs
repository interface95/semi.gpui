use super::tracks;
use std::cmp::Ordering;

#[test]
fn each_window_gets_the_same_tracks_in_the_same_order() {
    let mut library = tracks();
    let other = tracks();
    assert_eq!(library.len(), 20);
    assert_eq!(library[0].text("title"), "潮汐");
    assert_eq!(library[0].text("duration"), "5:12");
    assert_eq!(library[19].text("title"), "微光");

    library[0].edit("title", "　潮汐（现场版）  ").unwrap();
    assert_eq!(library[0].text("title"), "潮汐（现场版）");
    assert_eq!(library[1], other[1]);
    assert_eq!(other[0].text("title"), "潮汐");
    assert_eq!(tracks(), other);
}

#[test]
fn edited_text_is_searchable_and_moves_between_groups() {
    let mut library = tracks();
    let song = &mut library[0];
    for (key, value, query) in [
        ("title", "夏日回响", "日回"),
        ("artist", "Nova Duo", "nova duo"),
        ("album", "南方纪事", "纪事"),
        ("genre", "新古典", "古典"),
    ] {
        song.edit(key, value).unwrap();
        assert_eq!(song.text(key), value);
        assert!(song.matches(query));
    }
    assert!(song.matches(""));
    assert!(!song.matches("流行"));
    assert_eq!(library[0].compare(&library[2], "artist"), Ordering::Greater);
    library[0].edit("genre", "  民谣　").unwrap();
    assert_eq!(library[0].genre, library[1].genre);
    assert_eq!(library[0].text("genre"), library[1].text("genre"));
}

#[test]
fn duration_and_year_use_numeric_order_after_an_edit() {
    let mut library = tracks();
    library[0].edit("duration", " 10:01 ").unwrap();
    library[0].edit("year", " 1998 ").unwrap();
    assert_eq!(library[0].seconds, 601);
    assert_eq!(library[0].text("duration"), "10:01");
    assert_eq!(library[0].text("year"), "1998");
    assert_eq!(
        library[0].compare(&library[1], "duration"),
        Ordering::Greater
    );
    assert_eq!(library[0].compare(&library[1], "year"), Ordering::Less);
    for (value, seconds) in [("0:01", 1), ("01:59", 119), ("1092:15", u16::MAX)] {
        library[0].edit("duration", value).unwrap();
        assert_eq!(library[0].seconds, seconds);
    }
}

#[test]
fn invalid_input_does_not_overwrite_previous_values() {
    let mut song = tracks().remove(0);
    let title = "月".repeat(80);
    song.edit("title", &title).unwrap();
    let saved = song.clone();
    assert!(song.edit("title", &"月".repeat(81)).is_err());
    for key in ["title", "artist", "album", "genre", "duration", "year"] {
        assert!(song.edit(key, " 　").is_err());
    }
    for value in [
        "1:60", "1:5", "a:23", "+2:00", "1:+5", "23", "3:01:00", "1092:16", "65536:00", "0:00",
    ] {
        assert!(song.edit("duration", value).is_err(), "{value}");
    }
    for value in ["0000", "0100", "+202", "999", "10000", "202A", "2024年"] {
        assert!(song.edit("year", value).is_err(), "{value}");
    }
    assert!(song.edit("artist", "甲\n乙").is_err());
    assert!(song.edit("unknown", "值").is_err());
    assert_eq!(song, saved);
}
