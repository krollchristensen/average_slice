fn average(nums: &[i32]) -> f64 {
    // nums er en "slice": en reference til et sammenhængende stykke i32-tal
    // Vi skal beregne gennemsnittet: sum / antal

    // sum skal være i32, fordi hvert element i nums er i32
    let mut sum: i32 = 0;

    // Når vi itererer over en slice, får vi referencer til elementerne: n har typen &i32
    for n in nums {
        // n er &i32 (en reference), men sum er i32 (en værdi)
        // *n dereferencerer, så vi får selve tallet (i32) ud af referencen
        sum += *n;
    }

    // nums.len() er usize, og sum er i32.
    // Vi caster begge til f64 for at få decimaltal og undgå heltals-division.
    sum as f64 / nums.len() as f64
}

fn main() {
    // v ligger på heap (fordi det er en Vec), men v-variablen (pointer/len/cap) ligger på stack
    let v = vec![2, 4, 6, 8];

    // &v laver en slice (&[i32]) der dækker hele vectoren
    println!("{}", average(&v));

    // &v[1..3] laver en slice der dækker elementer med indeks 1 og 2 (slut er eksklusiv)
    // dvs. [4, 6]
    println!("{}", average(&v[1..3]));
}
