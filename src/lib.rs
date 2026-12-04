#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;
use std::{fmt, fs};
use std::process::exit;
use rand::distr::{Alphanumeric, SampleString};
use serde::{Deserialize, Serialize};
use url::Url;
use clap::Parser;

const NB_KEY_CHARACTERS: usize = 4;
const PATH:&str = "store.json";
#[derive(Serialize,Deserialize)]
pub struct ShortLink{
    pub url: String,
    pub key: String
}
impl ShortLink {

    /// ShortLink Constructor: creating ShortLink instance
    /// with a url and a key
    pub fn new(key: String, url: String)->Result<Self,String>{


        if key.trim().is_empty() {
            return Err(String::from("Error: key empty"));
        }

        if key.contains("http://") || key.contains("https://"){
            return Err(String::from("Error: key already have url scheme"))
        }

        match Url::parse(&url) {
            Ok(url_parsed) =>{

                if url_parsed.scheme() != "http" && url_parsed.scheme() != "https" {
                    return Err(String::from("Error: unsupported scheme"));
                }

                if url_parsed.host().is_none() {
                    return Err(String::from("Error: missing host"));
                }
                if url_parsed.scheme() == "http"{
                    let mut url_key = "http://".to_string();
                    url_key.push_str(&key);
                    return Ok(ShortLink{
                        url: url_parsed.to_string(),
                        key: url_key
                    })
                }else if url_parsed.scheme() == "https" {
                    let mut url_key = "https://".to_string();
                    url_key.push_str(&key);
                    return Ok(ShortLink{
                        url: url_parsed.to_string(),
                        key: url_key
                    })
                }else{
                    Err(String::from("Error: invalid url scheme"))
                }
            },
            Err(err) => Err(err.to_string())
        }
    }

    ///Getting the stored url
    pub fn get_url(&self)->&str {
        &self.url
    }

    ///Getting the stored key
    pub fn get_key(&self)->&str{
        &self.key
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct List {
    pub url_key: String,
    pub url: String,
}

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} lignes)", self.url_key, self.url)
    }
}

impl List {
    pub fn new() -> List {
        List {
            url_key: String::new(),
            url: String::new(),
        }
    }
}

#[derive(Serialize,Deserialize,Debug)]
pub struct ShortStore{
    pub links: HashMap<String, String>
}
impl ShortStore{

    ///ShortStore Constructor for a new instance
    pub fn new()->ShortStore{
        // fs::File::create_new(PATH).or(Err("create new json store error: ".to_string()));
        ShortStore {
            links: HashMap::new(),
        }
    }

    ///ShortStore insert into HashMap (InMemory)
    pub fn insert(&mut self, link: ShortLink)->Result<(),String>{

        if self.links.contains_key(&link.key) {
            return Err(String::from("Error: key already exist")); //key exist for a specific url
        }

        if !self.url_exist(&link.url) {
            self.links.insert(link.key,link.url);
            Ok(self.save()?)

        }else{
            Err(String::from("Error: url already exist"))
        }

    }

    ///ShortStore generate an Alphanumeric key
    pub fn generate_key() -> String {
        Alphanumeric.sample_string(&mut rand::rng(), NB_KEY_CHARACTERS)
    }

    fn url_exist(&self,url: &str)->bool{

        for v in self.links.values(){
            if *v == url.to_string(){
               return true
            }
        }
        false
    }

    ///ShortStore shorten an url
    /// Return the shortened url as a key
    pub fn shorten(&mut self, url: String) -> Result<String, String> {
        self.shorten_with_generator(url, Self::generate_key)
    }

    ///ShortStore shorten logic
    pub fn shorten_with_generator(&mut self, url: String, mut generate: impl FnMut() -> String)->Result<String,String>{

        for _ in 0..10 {

            let key_generated = generate();

            if !key_generated.contains("http://") && !key_generated.contains("https://"){

                let mut key_http = "http://".to_string();
                key_http.push_str(&key_generated);

                let mut key_https = "https://".to_string();
                key_https.push_str(&key_generated);

                if !self.links.contains_key(&key_http) && !self.links.contains_key(&key_https){
                    let link = ShortLink::new(
                        key_generated,
                        url,
                    )?;

                    let key = link.key.clone();

                    self.insert(link)?;
                    return Ok(key);
                }
            }
        }
        Err(String::from("Error: no free key found"))
    }

    ///ShortStore find the url with the given key
    pub fn resolve(&self, key: &str)->Option<&str>{
        self.links.get(key).map(String::as_str)
    }

    ///ShortStore save link into a file
    pub fn save(&self) -> Result<(),String>{
        self.save_with_writer(Self::writer)
    }

    //Writer for save function
    pub fn writer(path:&str, contents:&str) -> Result<(), String> {
        fs::write(path, contents).or(Err("can not write store into file".to_string()))
    }

    ///Save store logic
    ///save the store into a file.
    pub fn save_with_writer(&self, writer: impl Fn(&str,&str) -> Result<(),String>) -> Result<(),String> {

        serde_json::to_string_pretty(self).map_or_else(
            |err| {
                Err(err.to_string())
            },
            |content| {
                writer(PATH,&content)
            }
        )
    }

    pub fn reader(path:&str)->Result<String,String>{
        // fs::read_to_string(path).or(Err("can not read the file".to_string()));

        let f =  fs::read_to_string(path).unwrap_or_else(
            |c| {
                let file = fs::File::create(path).or(Err(String::from("can not create file")));
                file.err().unwrap_or(String::from("can not create file"))

            }
        );

        Ok(f)

        // let _ = fs::File::create(path).or(Err("can not create file".to_string()));
        // fs::read_to_string(path).or(Err("can not read the file".to_string()))

    }

    pub fn load_with_deserializer(&self, reader: impl FnOnce(&str)->Result<String,String>)->Result<Self, String>{

        let f = reader(PATH).map_or_else(
            |err|{
                Err(err.to_string())
            },
            |r|{
                let store:Self = serde_json::from_str(&r).unwrap_or_else(|_| ShortStore {
                    links: HashMap::new(),
                });
                Ok(store)
            });
        f
    }

    /// ShortStore load from json store file: \
    /// Ok --> ShortStore \
    /// Err --> File's error \
    /// if error from deserialization --> ShortStore empty
    pub fn load(&self) -> Result<Self, String> {
        self.load_with_deserializer(Self::reader)
    }

    ///Function to create list of the current element in the json file
    ///n is the maximum of element in that list.
    pub fn list(&self, mut n: u32) -> Result<Vec<List>, String> {
        if self.links.len() == 0 {
            return Ok(vec![]);
        };

        if n == 0 {
            return Err(String::from("n must be > 0"));
        }

        let mut key_values: Vec<List> = Vec::new();

        for kv in &self.links {
            key_values.push(List {
                url_key: kv.0.clone(),
                url: kv.1.clone(),
            });

            if n == 1 {
                break
            }
            n -= 1;
        }

        Ok(key_values)
    }
}

///CLI struct with arguments field and ShortStore field
#[derive(Debug)]
pub struct CliManager {
    pub args: Vec<String>,
    pub store: ShortStore,
}

impl CliManager {
    pub fn constructor(user_inputs: Vec<String>) -> CliManager {
        let link_store_initialize: ShortStore = ShortStore::new();

        CliManager {
            args: user_inputs,
            store: link_store_initialize,
        }
    }

    ///Get request arg after the flag
    pub fn get_request(&self) -> Option<String>{
        match self.args.get(2) {
            Some(res) => {
                let url = res.clone();
                Some(url)
            },
            None => None
        }
    }

    ///Get flags args
    pub fn get_flags(&mut self) -> &str { //TODO changing the return into a Option<String>
        match self.args.get(1){
            Some(value) => value,
            None => ""
        }
    }

    ///Get args request for the list
    pub fn get_list(&self) -> Result<(String, String, u32), String> {
        let mut tuple: (String, String, u32) = (String::new(), String::new(), 0);

        match self.args.get(0..4) {
            Some(args) => {
                tuple.0 = args[1usize].clone();
                tuple.1 = args[2usize].clone();
                let num = args[3usize].parse::<u32>();
                match num {
                    Ok(n) => {
                        tuple.2 = n;
                        Ok(tuple)
                    },
                    Err(err_parse) => {
                        Err(err_parse.to_string())
                    }
                }
            },
            None => Err(String::from("\
            invalid arguments\n\
            Usage:\n\
                shorty -l -n <n>\n
            "))
        }
    }

    pub fn router(&mut self)->Result<String,String>{
        self.router_with_flag(Self::get_flags)
    }
    pub fn router_with_flag(&mut self, flag: impl Fn(&mut CliManager)->&str)->Result<String,String>{

        let f = flag(self);

        match f {
            "-c"|"--create" => {
                match self.get_request() {
                    Some(url) => {
                        let mut url_key_store = self.store.load()?;
                        url_key_store.shorten(url)

                    },
                    None => Err(String::from("request not found"))
                }
            },
            "-g"|"--get" => {
                match self.get_request() {
                    Some(url_secret) => {
                        let url_key_store = self.store.load()?;
                        let r = url_key_store.resolve(url_secret.as_str());
                            match r {
                                Some(res) => {
                                    Ok(res.to_string())
                                },
                                None => Err(String::from("url key not found"))
                            }
                    }
                    None => Err(String::from("request not found"))
                }
            },
            "-l" | "--list" => {
                match self.get_list() {
                    Ok(tuple) => {
                        if tuple.1 != "-n".to_string() {
                            Err(String::from("\
                                Usage:\n
                                --> shorty -c|--create <url>\n
                                --> shorty -g|--get <url key>\n
                                --> shorty -l|--list -n <n> \n
                                "))
                        } else {
                            let mut element: String = String::new();
                            let num_return = tuple.2;
                            let store = self.store.load()?;
                            let list_vector_result = store.list(num_return);
                            let list: Vec<List> = list_vector_result?.into_iter().collect();
                            for l in list {
                                let result = match serde_json::to_string_pretty(&l) {
                                    Ok(e) => { e }
                                    Err(err) => { err.to_string() }
                                };
                                element = element + result.as_str();
                            };
                            Ok(element)
                        }
                    },
                    Err(err) => Err(err)
                }
            }
            _ => {
                Err(String::from("\
                Usage: \n
                --> shorty -c|--create <url>\n
                --> shorty -g|--get <url key>\n
                --> shorty -l|--list -n <n>\n
                "))
            }
        }
    }
}
