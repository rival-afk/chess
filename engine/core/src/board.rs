use crate::types::Color;
use crate::types::Piece;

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
    pub halfmove_clock: u16,
    pub fullmove_number: u16,
}

impl Board {
    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let mut err: String = String::new();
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
                    pieces[(line * 8 + column - 9) as usize] = Piece::from_fen_char(ch);

                    column += 1;
                }
            }

            if column != 9 || line != 9 {
                return Err(String::from("expected 8 columns in each line"))
            }

            line += 1;
        }

        return
    }
}