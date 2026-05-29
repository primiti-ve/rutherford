use rutherford::capability;

#[capability(fs::write)]
fn main() {
    std::fs::write("test.txt", "hello").unwrap();

    let text = std::fs::read("test.txt").unwrap();

    println!("{text:?}");
}
