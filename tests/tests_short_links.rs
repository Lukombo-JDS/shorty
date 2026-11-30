#![allow(dead_code, unused_variables, unused_imports)]

/// ShortLink's unit tests
#[cfg(test)]
mod tests_short_links {
    use shorty::ShortLink;

    #[test]
    fn rejects_empty_key() {
        let result = ShortLink::new(
            String::from(""),
            String::from("https://example.com"),
        );

        assert!(result.is_err());
    }

    #[test]
    fn rejects_whitespace_only_key() {
        let result = ShortLink::new(
            String::from("  "),
            String::from("http://exemple.com")
        );

        assert!(result.is_err())
    }

    #[test]
    fn rejects_blank_url(){
        let result = ShortLink::new(
            String::from("abc123"),
            String::from("  ")
        );

        assert!(result.is_err())
    }

    #[test]
    fn rejects_unsupported_url_sheme() {
        let result = ShortLink::new(
            String::from("abc123"),
            String::from("ftp://exemple.com")
        );

        assert!(result.is_err())
    }

    #[test]
    fn rejects_missing_only_host() {
        let result = ShortLink::new(
            String::from("abc123"),
            String::from("http://"));

        assert!(result.is_err())
    }


    #[test]
    fn store_valid_key_and_url() {

        let result = ShortLink::new(
            String::from("abc123"),
            String::from("http://exemple.com")
        );

        let shorty = result.expect("a valid key or url must be accepted");

        assert_eq!(shorty.get_key(),"http://abc123");
        assert_eq!(shorty.get_url(), "http://exemple.com/")
    }

    #[test]
    fn accepts_https_url(){

        let result = ShortLink::new(
            String::from("abc123"),
            String::from("https://exemple.com/")
        );

        let shorty = result.expect("a valid key or url must be accepted");

        assert_eq!(shorty.get_url(), "https://exemple.com/")
    }

    #[test]
    fn rejects_url_scheme_key_entry(){

        let r = ShortLink::new(
            "https://abc123".to_string(),
            "http://exemple.com".to_string());

        assert!(r.is_err())
    }

    #[test]
    fn normalize_url_without_path(){

        let result = ShortLink::new(
            String::from("abc123"),
            String::from("https://exemple.com"),
        );

        let shorty = result.expect("a valid key or url must be accepted");

        assert_eq!(shorty.get_url(),"https://exemple.com/")

    }
}