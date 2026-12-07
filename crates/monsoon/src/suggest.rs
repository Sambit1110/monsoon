fn distance(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut diagonal = prev[0];
        prev[0] = i;
        for j in 1..=b.len() {
            let above = prev[j];
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            prev[j] = (prev[j] + 1).min(prev[j - 1] + 1).min(diagonal + cost);
            diagonal = above;
        }
    }
    prev[b.len()]
}

/// How many single-character edits turn `a` into `b`.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    distance(&a, &b)
}

/// The closest candidate within 2 edits (1 edit for words of 3 letters or fewer), or None.
pub fn closest_word<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let w: Vec<char> = word.chars().collect();
    let limit = if w.len() <= 3 { 1 } else { 2 };
    let mut best = None;
    let mut best_distance = limit + 1;
    for &candidate in candidates {
        let c: Vec<char> = candidate.chars().collect();
        let d = distance(&w, &c);
        if d < best_distance {
            best = Some(candidate);
            best_distance = d;
        }
    }
    best
}
