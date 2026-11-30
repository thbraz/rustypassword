use std::io::Write;

pub fn write_password(path: String, password: &String, name: String) {
  let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
  writeln!(file, "{}: {}", name, password).unwrap();
}
