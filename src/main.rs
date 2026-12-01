#![allow(dead_code, unused_variables, unused_imports)]

use std::path::PathBuf;
// use std::{collections::HashMap, fs::{self, File}, io::{self, BufRead, BufReader, Error, Read, stdin}, path::PathBuf};
// use std::process::Command;
// use rand::distr::{Alphanumeric, SampleString};
// use url::Url;
// use std::fmt::Display;
// use serde::{Deserialize, Serialize, Serializer};
use shorty::{CliManager, ShortStore};

/// Object saving user url and its key.

fn main() {

    let arguments:Vec<String> = std::env::args().collect();

    let mut cli = CliManager::constructor(arguments);
    match cli.router() {
        Ok(res) => {
            println!("{}",res)
        }
        Err(error) => {
            eprintln!("{}", error)
        }
    }


}



