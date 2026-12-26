use crate::types::Color::*;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Color { White, Black }

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Figures { Pawn, Knight, Bishop, Rook, Queen, King }

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Piece { pub color: Color, pub kind: Figures }

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum MoveFlag {
    Normal,
    DoublePawnPush,
    EnPassant,
    Castle,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Move { pub from: u8, pub to: u8, pub promo: Option<Figures>, pub flag: MoveFlag }

pub fn line(sq: u8) -> u8 {
    return (sq - (sq % 8)) / 8;
}

pub fn column(sq: u8) -> u8 {
    return sq % 8;
}

pub fn sq(line: u8, column: u8) -> u8 {
    return line * 8 + column;
}

pub fn sq_from_str(s: &str) -> Option<u8> {
    let bytes: &[u8] = s.as_bytes();
    if bytes.len() != 2 || !(b'a'..=b'h').contains(&bytes[0]) || !(b'1'..=b'8').contains(&bytes[1]) {
        return None
    }

    let c: u8 = bytes[0] - b'a';
    let l: u8 = bytes[1] - b'1';
    let sq: u8 = l * 8 + c;
    Some(sq)
}

pub fn cl_to_str(c: u8, l: u8) -> String {
    let column: char = (b'a' + c) as char;
    let line: char = (b'1' + l) as char;
    return format!("{}{}", column, line)
}

pub fn sq_to_str(sq: u8) -> String {
    let l: u8 = line(sq);
    let c: u8 = column(sq);
    return cl_to_str(c, l)
}

impl Piece {
    pub fn to_fen_char(self) -> char {
        match (self.color, self.kind) {
            (Color::White, Figures::Pawn) => 'P',
            (Color::White, Figures::Knight) => 'N',
            (Color::White, Figures::Bishop) => 'B',
            (Color::White, Figures::Rook) => 'R',
            (Color::White, Figures::Queen) => 'Q',
            (Color::White, Figures::King) => 'K',

            (Color::Black, Figures::Pawn) => 'p',
            (Color::Black, Figures::Knight) => 'n',
            (Color::Black, Figures::Bishop) => 'b',
            (Color::Black, Figures::Rook) => 'r',
            (Color::Black, Figures::Queen) => 'q',
            (Color::Black, Figures::King) => 'k',
        }
    }

    pub fn from_fen_char(c: char) -> Option<Piece> {
        let is_upper = c.is_ascii_uppercase();
        let kind: Figures;
        match c.to_ascii_lowercase() {
            'p' => kind = Figures::Pawn,
            'n' => kind = Figures::Knight,
            'k' => kind = Figures::King,
            'q' => kind = Figures::Queen,
            'r' => kind = Figures::Rook,
            'b' => kind = Figures::Bishop,
            _ => return None
        }
        let color: Color = if is_upper { White } else { Black };
        Some(Piece { color, kind })
    }
}

// тесты от дипсика

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_roundtrip() {
        for i in 0..64u8 {
            let s = sq_to_str(i);
            assert_eq!(sq_from_str(&s), Some(i));
        }
    }

    #[test]
    fn piece_roundtrip() {
        for c in ['P','N','B','R','Q','K','p','n','b','r','q','k'] {
            let p = Piece::from_fen_char(c).unwrap();
            assert_eq!(p.to_fen_char(), c);
        }
    }

        #[test]
    fn sq_from_str_cases() {
        assert_eq!(sq_from_str("a1"), Some(0));
        assert_eq!(sq_from_str("h8"), Some(63));
        assert_eq!(sq_from_str("e2"), Some(12));
        assert_eq!(sq_from_str("e9"), None);
        assert_eq!(sq_from_str("z1"), None);
        assert_eq!(sq_from_str("e"), None);
        assert_eq!(sq_from_str("e22"), None);
    }

    #[test]
    fn sq_to_str_cases() {
        assert_eq!(sq_to_str(0), "a1");
        assert_eq!(sq_to_str(12), "e2");
        assert_eq!(sq_to_str(63), "h8");
    }

    #[test]
    fn column_line_cases() {
        assert_eq!(column(0), 0);
        assert_eq!(line(0), 0);
        assert_eq!(column(63), 7);
        assert_eq!(line(63), 7);
        assert_eq!(sq(1, 4), 12);  // ← см. проблему 2
    }

    #[test]
    fn piece_from_fen_cases() {
        assert_eq!(Piece::from_fen_char('P'), Some(Piece { color: Color::White, kind: Figures::Pawn }));
        assert_eq!(Piece::from_fen_char('k'), Some(Piece { color: Color::Black, kind: Figures::King }));
        assert_eq!(Piece::from_fen_char('x'), None);
        assert_eq!(Piece::from_fen_char('1'), None);
    }
}