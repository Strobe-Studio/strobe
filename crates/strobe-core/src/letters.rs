//! Small letters made of lines, for numbers and names in pictures. The player draws no text yet.
use strobe_player::Shape;

/// Capital letters and digits as lines: two digits are a point, across (0 to 4) and down (0 to 6). The player draws no text yet.
const LETTERS: &[(char, &str)] = &[
    ('0', "103041453616050110"), ('1', "112026 1636"), ('2', "01103041420646"), ('3', "0110304142334445361605 1333"), ('4', "36300444"), ('5', "400002324345361605"), ('6', "413010010516364544331304"),
    ('7', "004016"), ('8', "103041423313020110 1304051636454433"), ('9', "423313020110304145361605"), ('A', "0602204246 0444"), ('B', "06003041423303 3344453606"), ('C', "4130100105163645"), ('D', "00304145360600"),
    ('E', "40000646 0333"), ('F', "400006 0333"), ('G', "41301001051636454323"), ('H', "0006 4046 0343"), ('I', "1030 2026 1636"), ('J', "4045361605"), ('K', "0006 400346"),
    ('L', "000646"), ('M', "0600234046"), ('N', "06004640"), ('O', "103041453616050110"), ('P', "06003041423303"), ('Q', "103041453616050110 2446"), ('R', "06003041423303 2346"),
    ('S', "413010010213334445361605"), ('T', "0040 2026"), ('U', "000516364540"), ('V', "002640"), ('W', "0016233640"), ('X', "0046 4006"), ('Y', "002340 2326"),
    ('Z', "00400646"), ('_', "0646"), ('-', "1333"), ('.', "2526"), ('/', "0640"), ('+', "2125 0343"), ('(', "30111530"),
    (')', "10313510"),
];

/// From one letter to the next, and how high they are.
const STEP: f32 = 5.6;
pub const HIGH: f32 = 6.0;

/// How wide a line of words is, times the size.
pub fn wide(text: &str) -> f32 { (text.chars().count() as f32 * STEP - (STEP - 4.0)).max(0.0) }

/// The capital that stands for a letter.
fn plain(c: char) -> char {
    match c.to_uppercase().next().unwrap_or(c) {
        'À'..='Å' => 'A', 'Ç' => 'C', 'È'..='Ë' => 'E', 'Ì'..='Ï' => 'I', 'Ñ' => 'N', 'Ò'..='Ö' | 'Ø' => 'O', 'Ù'..='Ü' => 'U', 'Ý' => 'Y',
        c => c,
    }
}

/// The lines of some words, with the place of the letter each is in.
fn lines(text: &str) -> impl Iterator<Item = (usize, Vec<[f32; 2]>)> {
    text.chars().enumerate().filter(|(_, c)| *c != ' ').flat_map(|(n, c)| {
        let c = plain(c);
        // What is not known is a box.
        LETTERS.iter().find(|l| l.0 == c).map_or("0040460600", |l| l.1).split(' ').map(move |line| {
            let d: Vec<f32> = line.bytes().map(|b| (b - b'0') as f32).collect();
            (n, d.chunks_exact(2).map(|p| [n as f32 * STEP + p[0], p[1]]).collect())
        })
    })
}

/// Writes a line of words as shapes. A letter is 4 wide and 6 high, times the size.
pub fn write(text: &str, at: [f32; 2], size: f32, color: &str, id: &str, out: &mut Vec<Shape>) {
    let (mut letter, mut i) = (usize::MAX, 0);
    for (n, points) in lines(text) {
        i = if n == letter { i + 1 } else { 0 };
        letter = n;
        let points: Vec<[f32; 2]> = points.iter().map(|p| [at[0] + p[0] * size, at[1] + p[1] * size]).collect();
        out.push(Shape { stroke: Some(color.into()), width: (size * 0.75).max(1.0), ..Shape::from_points(format!("{id}-{n}-{i}"), &points, false) });
    }
}

/// The same as the path of an SVG.
pub fn path(text: &str, at: [f32; 2], size: f32) -> String {
    lines(text).map(|(_, points)| points.iter().enumerate().map(|(i, p)| format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, at[0] + p[0] * size, at[1] + p[1] * size)).collect::<String>()).collect()
}
