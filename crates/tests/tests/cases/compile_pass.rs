use rutherford::capability;

#[capability(fs::write)]
fn main() {
    std::fs::write("a.txt", "hello").unwrap();
}
