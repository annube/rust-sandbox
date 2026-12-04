

struct TestStr {
    _s: String,
    _b: bool,
    nums: [i32; 5]
}

fn main() {
    let t = TestStr {_s: String::from("jklfs2"), _b: true, nums: [1, 2, 3, 4, 5]};
    println!("{:?}", t.nums);
}
