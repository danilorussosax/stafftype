use stafftype::{lex, Kind, Pos};

#[test]
fn words_outside_voices_and_individual_notes_inside() {
    let source = "pitch concert\nscore { alto sax_1 { CDEF | } tenor { gabc | } }";
    let tokens = lex(source).unwrap();
    let collect = |kind| tokens.iter().filter(|t| t.kind == kind)
        .map(|t| t.raw).collect::<Vec<_>>();
    assert_eq!(collect(Kind::Word), ["pitch", "concert", "score", "alto", "sax_1", "tenor"]);
    assert_eq!(collect(Kind::Note), ["C", "D", "E", "F", "g", "a", "b", "c"]);
}

#[test]
fn longest_token_wins() {
    let tokens = lex("|: (3^^C__D=E @fff F3/2 :| || | |]").unwrap();
    let raw: Vec<_> = tokens.iter().map(|t| t.raw).collect();
    assert_eq!(raw, ["|:", "(3", "^^", "C", "__", "D", "=", "E", "@fff",
                     "F", "3", "/", "2", ":|", "||", "|", "|]", ""]);
    assert_eq!(tokens.iter().filter(|t| t.kind == Kind::Bar).count(), 5);
    assert_eq!(tokens[8].kind, Kind::Directive);
    assert_eq!(tokens[10].kind, Kind::Number);
    assert_eq!(tokens.last().unwrap().kind, Kind::Eof);
}

#[test]
fn spacing_comments_and_line_endings() {
    for newline in ["\r", "\n", "\r\n"] {
        let s = format!("CD\tE% à{newline}F");
        let tokens = lex(&s).unwrap();
        assert_eq!(tokens.len(), 6);
        assert!(!tokens[1].gap);
        assert!(tokens[2].gap);
        assert_eq!(tokens[3].kind, Kind::Eol);
        assert_eq!(tokens[3].pos.column, 8);
        assert_eq!(tokens[4].pos, Pos { line: 2, column: 1, byte: s.len() - 1 });
        assert!(tokens[4].gap);
        assert_eq!(tokens[5].pos.byte, s.len());
    }
}

#[test]
fn string_boundaries_and_errors() {
    let source = r#"title "100% \"sax\" \\ 🎷" % ignored"#;
    let tokens = lex(source).unwrap();
    assert_eq!(tokens.len(), 3);
    assert_eq!(tokens[1].kind, Kind::String);
    assert_eq!(tokens[1].raw, r#""100% \"sax\" \\ 🎷""#);
    for s in ["\"bad\\n\"", "\"bad\n\"", "\"bad\\", "\""] {
        let err = lex(&format!("title {s}")).unwrap_err();
        assert_eq!(err.code, "E001");
        assert_eq!(err.pos.column, 7);
    }
}

#[test]
fn style_to_music_and_source_offsets() {
    let source = "style {\ntext-font: \"A♭\"\n}\nAB";
    let tokens = lex(source).unwrap();
    assert!(tokens.iter().any(|t| t.kind == Kind::Word && t.raw == "text-font"));
    assert_eq!(tokens.iter().filter(|t| t.kind == Kind::Note).count(), 2);
    for t in tokens {
        assert_eq!(&source[t.pos.byte..t.pos.byte + t.raw.len()], t.raw);
    }
}
