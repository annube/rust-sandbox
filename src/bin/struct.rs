

struct TestStr {
    s: String,
    b: bool,
    nums: [i32; 5]
}

fn main() {
    let t = TestStr {s: String::from("jklfs2"), b: true, nums: [1, 2, 3, 4, 5]};
    println!("{:?}", t.nums);
}
