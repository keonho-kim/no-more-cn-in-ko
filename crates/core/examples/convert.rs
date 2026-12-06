use std::io::{self, Read};
fn main() -> io::Result<()> {
    let mut text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        io::stdin().read_to_string(&mut text)?;
    }
    print!("{}", no_more_cn_in_ko::convert(&text));
    Ok(())
}
