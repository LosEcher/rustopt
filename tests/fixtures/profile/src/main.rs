fn main() {
    let v: Vec<u64> = (0..1000u64).map(|x| x * x + 7).collect();
    println!("{}", v.iter().sum::<u64>());
}
