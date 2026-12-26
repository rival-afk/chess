use crate::types::Color;
use crate::types::Color::*;
use crate::types::Piece;
use crate::types::sq_from_str;
use crate::types::sq_to_str;
use crate::types::Move;


pub const WK: u8 = 0b0001; // 1
pub const WQ: u8 = 0b0010; // 2
pub const BK: u8 = 0b0100; // 4
pub const BQ: u8 = 0b1000; // 8
pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
//                             └─────────────────────┬────────────────────┘
//                                              расстановка
// "w" - чей ход, "KQkq" - рокировки, "-" - взятие на проходе, "0" - halfmove clock, "1" - fullmove number

pub struct Board {
    pub pieces: [Option<Piece>; 64],
    pub side_to_move: Color,
    pub castling: u8,
    pub ep_square: Option<u8>,
    pub halfmove_clock: u8,
    pub fullmove_number: u8,
}

pub struct Undo {
    pub captured: Option<Piece>,
    pub castling: u8,
    pub ep_square: Option<u8>,
    pub halfmove_clock: u8,
    pub fullmove_number: u8,
}

impl Board {
    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() != 6 {
            return Err(String::from("expected 6 fields"))
        }
        
        let mut lines: Vec<&str> = fields[0].split('/').collect();
        if lines.len() != 8 {
            return Err(String::from("expected 8 lines"))
        } 
        lines.reverse();

        let mut pieces = [None; 64];
        let mut line: u8 = 1;
        for row in lines.iter() {
            let mut column: u8 = 1;
            
            for ch in row.chars() {
                if ch.is_ascii_digit() {
                    if (ch as u8) - b'0' < 1 || (ch as u8) - b'0' > 8 {
                        return Err(String::from("expected 8 columns per line"));
                    }
                    column += (ch as u8) - b'0';
                } else {
                    let piece: Piece = Piece::from_fen_char(ch).ok_or_else(|| format!("bad piece char: '{}'", ch))?;
                    pieces[(line * 8 + column - 9) as usize] = Some(piece);
                    column += 1;
                }
            }

            if column != 9 {
                return Err(String::from("expected 8 columns per line"))
            }

            line += 1;
        }

        if line != 9 {
            return Err(String::from("expected 8 lines"))
        }

        let side_to_move: Color = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(String::from("in turn expected 'w' or 'b'"))
        };

        let mut castling: u8 = 0;
        if fields[2] != "-" {
            for ch in fields[2].chars() {
                let bit: u8 = match ch {
                    'K' => 0b0001,
                    'Q' => 0b0010,
                    'k' => 0b0100,
                    'q' => 0b1000,
                    _ => return Err(String::from("expected 'K', 'Q', 'k', 'q' or '-' in castlings"))
                };
                
                if (castling & bit) != 0 {
                    return Err(String::from(format!("found '{}' twice", ch)))
                }

                castling |= bit
            }
        }

        let ep_square: Option<u8> = if fields[3] == "-" {
            None
        } else {
            Some(sq_from_str(fields[3]).ok_or_else(|| format!("bad ep square: {}", fields[3]))?)
        };

        let halfmove_clock: u8 = fields[4].parse::<u8>().map_err(|e| format!("Неверный формат halfmove_clock: {}", e))?;

        let fullmove_number: u8 = fields[5].parse::<u8>().map_err(|e| format!("Неверный формат halfmove_clock: {}", e))?;

        Ok(Board { pieces, side_to_move, castling, ep_square, halfmove_clock, fullmove_number })
    }

    pub fn to_fen(&self) -> String {
        let mut fen: String = String::new();

        for (line_id, line) in self.pieces.chunks(8).rev().enumerate() {
            if line_id != 0 {
                fen.push('/');
            }

            let mut space: u8 = 0;
            for &cell in line {
                match cell {
                    Some(piece) => {
                        if space != 0 {
                            fen.push((b'0' + space) as char);
                            space = 0;
                        }
                        fen.push(piece.to_fen_char());
                    }
                    None => space += 1,
                }
            }

            if space != 0 {
                fen.push((b'0' + space) as char);
            }
        }

        fen.push(' ');
        match self.side_to_move {
            White => fen.push('w'),
            Black => fen.push('b'),
        }

        fen.push(' ');
        if self.castling == 0 {
            fen.push('-');
        } else {
            if (self.castling & WK) != 0 {
                fen.push('K');
            }
            if (self.castling & WQ) != 0 {
                fen.push('Q');
            }
            if (self.castling & BK) != 0 {
                fen.push('k');
            }
            if (self.castling & BQ) != 0 {
                fen.push('q');
            }
        }

        fen.push(' ');
        let ep_str: String = match self.ep_square {
            None => String::from("-"),
            Some(sq) => sq_to_str(sq),
        };
        fen.push_str(&ep_str);

        fen.push(' ');
        fen.push_str(&self.halfmove_clock.to_string());
        fen.push(' ');
        fen.push_str(&self.fullmove_number.to_string());

        return fen
    }

    pub fn make_move(&mut self, m: Move) -> Undo {
        let piece = self.pieces[m.from].unwrap();



        let rollback: Undo = Undo { captured: self.pieces, castling: self.castling, ep_square: self.ep_square,  halfmove_clock: self.halfmove_clock, fullmove_number: self.fullmove_number };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Figures, Piece, Color};

    #[test]
    fn fen_roundtrip() {
        for fen in [STARTING_FEN, /* kiwipete, ep-позиция, без рокировок */] {
            let b = Board::from_fen(fen).unwrap();
            assert_eq!(b.to_fen(), fen);
        }
    }

    #[test]
    fn startpos_squares() {
        let b = Board::from_fen(STARTING_FEN).unwrap();
        assert_eq!(b.pieces[0], Some(Piece { color: Color::White, kind: Figures::Rook }));   // a1
        assert_eq!(b.pieces[4], Some(Piece { color: Color::White, kind: Figures::King }));   // e1
        assert_eq!(b.pieces[60], Some(Piece { color: Color::Black, kind: Figures::King }));  // e8
        assert_eq!(b.pieces[63], Some(Piece { color: Color::Black, kind: Figures::Rook }));  // h8
        assert_eq!(b.pieces[20], None);  // e3 пусто
    }

    #[test]
    fn startpos_fields() {
        let b = Board::from_fen(STARTING_FEN).unwrap();
        assert_eq!(b.side_to_move, Color::White);
        assert_eq!(b.castling, WK | WQ | BK | BQ);
        assert_eq!(b.ep_square, None);
        assert_eq!(b.halfmove_clock, 0);
        assert_eq!(b.fullmove_number, 1);
    }

    #[test]
    fn ep_square() {
        let b = Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
        assert_eq!(b.ep_square, Some(20));
    }

    #[test]
    fn from_fen_errors() {
        assert!(Board::from_fen("garbage").is_err());
        assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0").is_err());  // 5 полей
        assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR x KQkq - 0 1").is_err());  // x не ход
        assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq z9 0 1").is_err());  // битый ep
    }
}