#![allow(dead_code, unused_variables, unused_imports)]
#[cfg(test)]
mod tests_short_store {
    use std::path::PathBuf;
    use shorty::{ShortStore, ShortLink, List};
    
    const NB_KEY_CHARACTERS:usize = 12;

    const DATA:&str = r#"
            {
                "links": {
                    "https://abc123":"https://exemple.com",
                    "http://def456":"http://exemple_2.com"
                }
            }
        "#;

    const DATA_LIST:&str = r#"
            {
                "links": {
                    "https://abc123":"https://exemple.com",
                    "http://def456":"http://exemple2.com",
                    "http://ghi789":"http://exemple3.com",
                    "http://jkl101112":"http://exemple4.com",
                    "http://mno131415":"http://exemple5.com"
                }
            }
        "#;



    #[test]
    fn verify_exact_content_extracted(){

        let data_tuple: Vec<(&str,&str)> = Vec::from([
            ("https://abc123","https://exemple.com"),
            ("http://def456","http://exemple2.com"),
            ("http://ghi789","http://exemple3.com"),
            ("http://jkl101112","http://exemple4.com"),
            ("http://mno131415","http://exemple5.com")
        ]);

        let store = ShortStore::new();
        let reader = |a:&str|{
            Ok(DATA_LIST.to_string())
        };

        let links_resolved = store.load_with_deserializer(reader).expect("invalid reader: ");

        let list_res = links_resolved.list(4);
        let list = list_res.unwrap();
        println!("{:?}", list);



        assert!(
            list.contains(&List{
                url_key: data_tuple[3].0.to_string(),
                url: data_tuple[3].1.to_string()
            })
        );
    }

    #[test]
    fn verify_exact_count(){
        let store = ShortStore::new();
        let reader = |a:&str|{
            Ok(DATA_LIST.to_string())
        };

        let links_resolved = store.load_with_deserializer(reader).expect("invalid reader: ");

        for n in 1..6 {
            let list_res = links_resolved.list(n);
            let list = list_res.unwrap();
            println!("{:?}", list);

            assert_eq!(list.len() as u32, n);
        }
    }

    #[test]
    fn verify_list_is_generated(){
        let store = ShortStore::new();
        let reader = |a:&str|{
            Ok(DATA.to_string())
        };

        let links_resolved = store.load_with_deserializer(reader).expect("invalid reader: ");
        let list = links_resolved.list(2);
        assert!(list.is_ok())
    }

    #[test]
    fn rejects_url_already_in_store(){
        let mut store = ShortStore::new();
        let reader = |a:&str|{
            Ok(DATA.to_string())
        };

        let generate = ||{
            "http://ghi789".to_string()
        };

        let links_resolved = store.load_with_deserializer(reader).expect("invalid reader: ");

        let url_key = store.shorten_with_generator("http://exemple_2.com".to_string(), generate);

        assert!(url_key.is_err());

    }


    /*
     * load Tests
     */
    #[test]
    fn verify_links_loaded_into_store(){

        let store = ShortStore::new();

        let reader = |a:&str|{
            Ok(DATA.to_string())
        };

        let links_resolved = store.load_with_deserializer(reader).expect("invalid reader: ");

        //assert!(store.load().is_ok());
        assert_eq!(links_resolved.links.len(),2)
    }

    // #[test]
    // fn verify_links_loaded() {
    //
    //     let mut store = ShortStore::new();
    //     store.shorten("https://discord.com".to_string()).expect("can not shorten the url");
    //     store.shorten("https://youtube.com".to_string()).expect("can not shorten the url");
    //     let writer = |p:&str, c:&str| {
    //         Ok(())
    //     };
    //     let _ = store.save_with_writer(writer);
    //
    //     // let links_resolved = store.load(path).expect("Error: can not load the file");
    //
    //     assert!(store.load().is_ok())
    // }

    /*
     * save Tests
     */

    #[test]
    fn verify_store_consistency(){
        let mut store = ShortStore::new();

        let url_key = store.shorten("http://localhost".to_string())
            .expect("valid url: ");

        let writer = |p:&str, c:&str|{
            Ok(())
        };

        assert!(store.save_with_writer(writer).is_ok());
        assert_eq!(store.resolve(&url_key),Some("http://localhost/"))

    }

    #[test]
    fn verify_links_serialized(){

        let mut store = ShortStore::new();

        let _shorten = store.shorten("https://discord.com".to_string()).expect("Error: invalid url or no free key");

        let writer = |p:&str,c:&str|{
            Ok(())
        };

        assert_eq!(store.links.len(),1);
        assert!(store.save_with_writer(writer).is_ok())

    }

    /*
     * Shorten Tests
     */

    fn always_taken()->String{
        "Taken001".to_string()
    }

    #[test]
    fn rejects_after_10_attempts(){

        let mut short_store = ShortStore::new();

        let shorty = ShortLink::new(
            "Taken001".to_string(),
            "https://twitch.com".to_string()).expect("Error: can not create new link");

        println!("ShortLink key: {}", shorty.get_key());
        println!("ShortLink url: {}", shorty.get_url());

        short_store.insert(shorty).expect("Error: can not insert a new link");

        let mut calls = 0;
        let generate = || {
            calls+=1;
            always_taken()
        };

        let result = short_store.shorten_with_generator("https://go.com".to_string(), generate);

        assert_eq!(calls,10);
        assert!(result.is_err());
        assert_eq!(short_store.resolve("https://Taken001"), Some("https://twitch.com/"));
        assert_eq!(short_store.links.len(),1)

    }

    #[test]
    fn retries_after_collision(){

        let mut short_store = ShortStore::new();

        let shorty = ShortLink::new(
            "Taken001".to_string(),
            "https://twitch.com".to_string())
            .expect("Error: can not create new link");

        let _ = short_store.insert(shorty).expect("Error: can not insert link");

        let mut calls = 0;

        let generate = || {
            calls+=1;
            if calls == 1{
                "Taken001".to_string()
            }else{
                "Free0001".to_string()
            }
        };

        let result = short_store.shorten_with_generator(
            "https://exemple.com".to_string(), generate)
            .expect("Error: new try must found a free key");

        assert_eq!(calls,2);
        assert_eq!(result,"https://Free0001");
        assert_eq!(short_store.links.len(),2);
        assert_eq!(short_store.resolve("https://Free0001"),Some("https://exemple.com/"));
        assert_eq!(
            short_store.resolve("https://Taken001"),
            Some("https://twitch.com/")
        )

    }

    #[test]
    fn rejects_same_generate_key(){
        let mut short_store = ShortStore::new();

        let _r = short_store.shorten_with_generator(
            "https://exemple.com".to_string(),
            always_taken
        ).expect("Error: can not generate a new key");

        let res = short_store.shorten_with_generator(
            "https://exemple_2.com".to_string(),
            always_taken);

        assert!(res.is_err());
        assert_eq!(
            short_store.resolve("https://Taken001"),
            Some("https://exemple.com/")
        );
        assert_eq!(short_store.links.len(),1)

    }

    #[test]
    fn shorten_stores_destination(){

        let mut short_store = ShortStore::new();

        let result = short_store.shorten("https://exemple.com/article".to_string());

        let key = result.expect("Error: can not shorten this url");

        let url_resolved = short_store.resolve(&key).expect("Error: url not found");

        assert_eq!(url_resolved,"https://exemple.com/article")
    }

    #[test]
    fn shorten_rejects_invalid_url(){

        let mut short_store = ShortStore::new();

        assert!(short_store.shorten("https://".to_string()).is_err());
        assert!(short_store.links.is_empty())
    }

    /*
     * Generate Key Tests
     */

    #[test]
    fn verify_generate_key_is_alphanumeric(){
        let key = ShortStore::generate_key();

        assert_eq!(key.len(), NB_KEY_CHARACTERS);
        assert!(key.chars().all(|character| character.is_ascii_alphanumeric()));
    }

    /*
     * Insert Tests
     */

    #[test]
    fn store_key_url() {
        let mut shorty_store = ShortStore::new();
        let shorty = ShortLink::new(
            String::from("abc123"),
            String::from("https://youtube.com")).expect("error: can not create link");

        let inserted = shorty_store.insert(shorty);
        assert!(inserted.is_ok());

        assert_eq!(
            shorty_store.links.get("https://abc123").map(String::as_str),
            Some("https://youtube.com/")
        )

    }

    #[test]
    fn rejects_same_key_insertion(){
        let mut shorty_store = ShortStore::new();
        let shorty_1 = ShortLink::new(
            String::from("abc123"),
            String::from("https://discord.com")).expect("error: can not create link");

        let _ = shorty_store
            .insert(shorty_1)
            .expect("the first insert must succeed");

        let shorty_2 = ShortLink::new(
            String::from("abc123"),
            String::from("https://youtube.com")).expect("error: can not create link");

        let inserted = shorty_store.insert(shorty_2);
        assert!(inserted.is_err());

        assert_eq!(
            shorty_store.links.get("https://abc123")
                .map(String::as_str),
            Some("https://discord.com/")
        )

    }

    #[test]
    fn return_the_right_url(){

        let shorty_1 = ShortLink::new(
            String::from("abc123"),
            String::from("https://youtube.com"));

        let shorty_2 = ShortLink::new(
            String::from("def456"),
            String::from("http://localhost"));

        let shorty_3 = ShortLink::new(
            String::from("ghi789"),
            String::from("https://twitch.com"));

        let mut shorty_store = ShortStore::new();

        shorty_store.insert(shorty_1.expect("Error: invalid link"))
            .expect("invalid insert");

        shorty_store.insert(shorty_2.expect("Error: invalid link"))
            .expect("invalid insert");

        shorty_store.insert(shorty_3.expect("Error: invalid link"))
            .expect("invalid insert");

        assert_eq!(
            shorty_store.resolve("https://ghi789"),
            Some("https://twitch.com/")
        );

        assert_eq!(
            shorty_store.resolve("1234"),
            None
        )




    }
}
