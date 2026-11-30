//! Find attacked squares from a chess position.
//!
//! ```rust
//! use chess_attacks::{attacks, Input};
//! let input: Input = serde_json::from_str(r#"{"placement":"8/8/8/8/8/8/8/1N6","square":"b1"}"#)?;
//! let result = attacks(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["d2","a3","c3"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub placement: String,
    pub square: String,
}

/// Takes the piece-placement field of standard FEN and a source square, with no promoted-piece markers. Includes defended occupied squares and geometric attacks by pinned pieces. Results follow a1-to-h8 square order.
pub fn attacks(input: &Input) -> Result<Vec<String>, &'static str> {
    let mut board = [[b' '; 8]; 8];
    let ranks: Vec<_> = input.placement.split('/').collect();
    if ranks.len() != 8 {
        return Err("Expected eight FEN ranks");
    }
    for (index, rank) in ranks.iter().enumerate() {
        let mut x = 0;
        let mut digit = false;
        for c in rank.bytes() {
            if (b'1'..=b'8').contains(&c) && !digit {
                x += usize::from(c - b'0');
                digit = true;
            } else if b"prnbqkPRNBQK".contains(&c) && x < 8 {
                board[7 - index][x] = c;
                x += 1;
                digit = false;
            } else {
                return Err("Invalid FEN piece placement");
            }
            if x > 8 {
                return Err("FEN rank exceeds eight squares");
            }
        }
        if x != 8 {
            return Err("Incomplete FEN rank");
        }
    }
    let [file, rank] = *input.square.as_bytes() else {
        return Err("Invalid square");
    };
    if !(b'a'..=b'h').contains(&file) || !(b'1'..=b'8').contains(&rank) {
        return Err("Invalid square");
    }
    let x = (file - b'a') as i32;
    let y = (rank - b'1') as i32;
    let piece = board[y as usize][x as usize];
    let kind = piece.to_ascii_lowercase();
    let mut squares = Vec::new();
    for target_y in 0_i32..8 {
        for target_x in 0_i32..8 {
            let dx = target_x - x;
            let dy = target_y - y;
            if dx == 0 && dy == 0 {
                continue;
            }
            let diagonal = dx.abs() == dy.abs();
            let straight = dx == 0 || dy == 0;
            let attacks = match kind {
                b'p' => dx.abs() == 1 && dy == if piece.is_ascii_uppercase() { 1 } else { -1 },
                b'n' => dx.abs() * dy.abs() == 2,
                b'k' => dx.abs().max(dy.abs()) == 1,
                b'r' | b'b' | b'q' if (kind != b'r' && diagonal) || (kind != b'b' && straight) => {
                    (1..dx.abs().max(dy.abs())).all(|i| {
                        board[(y + dy.signum() * i) as usize][(x + dx.signum() * i) as usize]
                            == b' '
                    })
                }
                _ => false,
            };
            if attacks {
                squares.push(format!(
                    "{}{}",
                    char::from(b'a' + target_x as u8),
                    target_y + 1
                ));
            }
        }
    }
    Ok(squares)
}
