use rutherford::capability;

#[capability(fs::write)]
fn main() {
    std::fs::read("a.txt").unwrap();
}
