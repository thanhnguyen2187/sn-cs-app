fn tadd_ok(x: i32, y: i32) -> bool {
    let sum = x.wrapping_add(y);
    sum >= x && sum >= y
}


fn main() {
    println!("{}", tadd_ok(i32::MAX, 0));
    println!("{}", tadd_ok(i32::MAX, 1));
    println!("{}", tadd_ok(i32::MAX, 2));
}