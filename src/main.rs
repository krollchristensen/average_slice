fn average(nums: &[i32]) -> f64 {
    // 1) beregn sum med en løkke
    let mut sum: i32 = 0;
    for n in nums {
        sum += *n;
    }

    // 2) returnér sum / længde (cast til f64 for at undgå heltalsdivision)
    sum as f64 / nums.len() as f64
}

fn main() {
    let v = vec![2, 4, 6, 8];
    println!("{}", average(&v));
    println!("{}", average(&v[2..3]));
}
