#![allow(dead_code, unused_variables, unused_imports)]
///CLIManager's unit tests
#[cfg(test)]
mod tests_cli_manager {
    use std::collections::HashMap;
    use std::process::Command;
    use shorty::CliManager;
    use shorty::ShortStore;

    fn flag_with_manager(cli:&mut CliManager) -> &str{

        cli.get_flags()
    }

    #[test]
    fn validate_shorten_result(){
        let binary = String::from("shorty");
        let flag = String::from("-c");
        let url = String::from("http://gta.com");
        let inputs = vec![binary,flag,url];

        let mut cli = CliManager::constructor(inputs);

        let res = cli.router();
        let key_url = res.as_ref().expect("can not get key url from the store");
        let store = cli.store.links.get(key_url.as_str());

        println!("{}", res.as_ref().unwrap());

        assert!(res.is_ok());
        let key_url_created = res.as_ref().expect("can not get the key url generated");
        assert_eq!(key_url_created, key_url)

    }

    #[test]
    fn error_request_not_found(){

        let binary = String::from("shorty");
        let flag = String::from("-g");
        let url = String::from("http://gta.com");
        let inputs = vec![binary,flag.clone(),url];
        let mut cli = CliManager::constructor(inputs);

        let f = flag_with_manager(&mut cli);

        assert_eq!(f.to_string(),flag)

    }

    #[test]
    fn verify_error_usage(){
        let binary = String::from("shorty");
        let flag = String::from("d");
        let inputs:Vec<String> = vec![binary,flag];
        let mut cli = CliManager::constructor(inputs);
    
        assert!(cli.router().is_err());
        println!("{:?}", cli.router());
        assert_eq!(cli.router(), Err("Usage:--> shorty -c|--create <url>--> shorty -g|--get <url key>".to_string()))
    }

    #[test]
    fn verify_got_flag(){
        
        let binary = "shorty".to_string();
        let flag = "-g".to_string();
        let url = "http://gta.com".to_string();

        let mut cli = CliManager::constructor(vec![binary,flag,url]);

        assert_eq!(cli.get_flags(),"-g")

    }

    #[test]
    fn verify_constructor_initialized(){

        let binary = "shorty".to_string();
        let flag= "-g".to_string();
        let url = "http://gta.com".to_string();

        // println!("inputs stdout: {:?}",inputs);

        let cli = CliManager::constructor(vec![binary,flag,url]);

        println!("CLI: {:?}", cli.args);
        assert_eq!(cli.args.len(), 3);
        assert_eq!(cli.store.links, HashMap::new());
        assert_eq!(cli.store.links.len(), 0);
    }
}