//! Translate short prefixes without rewriting the user's source or positions.
use super::*;

pub(super) fn prefix(token: Token<'_>) -> Result<(&str, Option<&str>)> {
    let raw = token.raw;
    if token.kind == Kind::String {
        return Ok(("@chord", None));
    }
    if !raw.starts_with('!') {
        return Ok((raw, None));
    }
    let body = &raw[1..raw.len()-1];
    let name = match body {
        "<" | "cresc" => "@cresc",
        ">" | "dim" => "@dim",
        "end" => "@end",
        "Ped" => "@pedal",
        "Ped*" => "@repedal",
        "*" => "@release",
        "loco" => "@loco",
        "8va" | "8vb" | "15ma" | "15mb" => return Ok(("@ottava", Some(body))),
        "/" => return Ok(("@tremolo", Some("1"))),
        "//" => return Ok(("@tremolo", Some("2"))),
        "///" => return Ok(("@tremolo", Some("3"))),
        "tr" => "@trill",
        "tr(" => "@trillstart",
        "tr)" => "@trillend",
        "x" => "@cross",
        s if s.starts_with('x') && s[1..].bytes().all(|c|c.is_ascii_digit()) =>
            return Ok(("@cross",Some(&s[1..]))),
        "arp" => "@arpeggio",
        "gliss" => "@gliss",
        "sf" => "@sf", "fz" => "@fz",
        "ppp" => "@ppp", "pp" => "@pp", "p" => "@p",
        "mp" => "@mp", "mf" => "@mf",
        "f" => "@f", "ff" => "@ff", "fff" => "@fff",
        s if s.starts_with(|c: char| c.is_ascii_digit()) => return Ok(("@finger", Some(s))),
        _ => return Err(Error::new(token.pos, "E100", format!("Segno sconosciuto {raw}"))),
    };
    Ok((name, None))
}

pub(super) fn ornament_code(name: &str) -> Option<u32> {
    Some(match name {
        "trill" => 0xe566, "turn" => 0xe567, "mordent" => 0xe56c,
        "invertedturn" => 0xe568, "lowermordent" => 0xe56d, "fermata" => 0xe4c0,
        "downbow" => 0xe610, "upbow" => 0xe612, "accent" => 0xe4a0,
        "marcato" => 0xe4ac, "tenuto" => 0xe4a4, "staccatissimo" => 0xe4a6,
        _ => return None,
    })
}

impl Parser<'_> {
    pub(super) fn sign_argument(&mut self, short: Option<&str>) -> Result<String> {
        if let Some(value) = short {
            return Ok(value.to_owned());
        }
        self.tight()?;
        self.need("(")?;
        self.tight()?;
        let arg = self.string()?;
        self.tight()?;
        self.need(")")?;
        if arg.trim().is_empty() {
            return Err(self.err("E209", "Argomento musicale vuoto"));
        }
        Ok(arg)
    }

    pub(super) fn fingering(&mut self, short: Option<&str>) -> Result<String> {
        let fingers = self.sign_argument(short)?;
        for entry in fingers.split(',') {
            match entry.as_bytes() {
                [b'0'..=b'5'] | [b'0'..=b'5', b'-', b'0'..=b'5'] => (),
                _ => return Err(self.err("E209", "Dita 0–5, separate da virgole. Usa il trattino per la sostituzione")),
            }
        }
        Ok(fingers)
    }
}
