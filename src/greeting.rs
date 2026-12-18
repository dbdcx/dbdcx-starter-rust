pub fn greet(name: &str) -> String {
    if name.is_empty() {
        return "Hello!".to_owned();
    }
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn greets_with_or_without_a_name() {
        assert_eq!(greet("Ada"), "Hello, Ada!");
        assert_eq!(greet(""), "Hello!");
    }
}
