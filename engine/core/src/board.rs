use crate::types::Color;
use crate::types::Piece;
use crate::types::sq_from_str;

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
}