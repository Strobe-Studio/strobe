//! Names that were nearly right.

/// How many letters have to be put in, left out or changed to get from one word to another.
pub fn apart(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let new = (corner + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], new);
        }
    }
    row[b.len()]
}

/// " Did you mean Ball?", or nothing when no name is near. At least one letter has to be the same.
pub(crate) fn hint<'a>(word: &str, names: impl Iterator<Item = &'a str>) -> String {
    names.map(|n| (apart(&n.to_lowercase(), &word.to_lowercase()), apart(n, word), n))
        .filter(|(d, _, n)| *d <= 2 && *d < n.rsplit('/').next().unwrap_or("").chars().count()).min()
        .map_or(String::new(), |(_, _, n)| format!(" Did you mean {n}?"))
}
