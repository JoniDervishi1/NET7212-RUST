use regex::Regex;
use std::collections::HashSet;
use std::io;
use anyhow::Result;

fn main() -> Result<()> {
    let names = names("https://www.liberation.fr");
    println!("{names:?}");
    Ok(())
}

fn extract_names(s: &str) -> HashSet<String>{
        let re = Regex::new(r#"\p{Uppercase}\p{Lowercase}+ \p{Uppercase}\p{Lowercase}+"#).unwrap();

        //let mut vector= vec![];
        let mut hashset: HashSet<String> = HashSet::new();

        for m in re.find_iter(s){
            let string = m.as_str().to_owned();
            //vector.push(string); //create owned data from borrowed, since the matches would otherwise just be destroyed after the loop
            hashset.insert(string);
        }
        //vector
        hashset
}

fn names(url: &str) -> Result<HashSet<String>, Error>{
    let response = reqwest::blocking::get(url)?;

    if !response.status().is_success() {
        return Err(Error::BadHttpResult(response.status().as_u16()));
    }

    let str = response.text()?;

    let re = Regex::new(r#"\p{Uppercase}\p{Lowercase}+ \p{Uppercase}\p{Lowercase}+"#).unwrap();

        //let mut vector= vec![];
    let mut hashset = extract_names(&str);
    Ok(hashset)
}

fn write_to_disk(path: &str, data: Vec<String>) -> Result<(), io::Error>{
    let mut content = data.join("\n");
    content.push('\n');
    std::fs::write(path, content)
}
#[derive(Debug, thiserror::Error)]


//#[derive(Debug)]
//enum Error {
//    Reqwest(reqwest::Error),
//    BadHttpResult(u16),
//}
enum Error {
    #[error("Wrong HTTP status code: {0}")]
    BadHttpResult(u16),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
}


//impl From<reqwest::Error> for Error {
//    fn from(e: reqwest::Error) -> Error {
//        // Encapsulate the error into a Error::Reqwest variant
//        Error::Reqwest(e)
//    }
//}


fn get(url: &str) -> Result<String, Error> {
    let response = reqwest::blocking::get(url)?;

    if !response.status().is_success() {
        return Err(Error::BadHttpResult(response.status().as_u16()));
    }

    Ok(response.text()?)
}

/*
let response = match reqwest::blocking::get(url) {
    Ok(response) => response,
    Err(error) => return Err(error),
};

let body = match response.text() {
    Ok(body) => body,
    Err(error) => return Err(error),
};
 */