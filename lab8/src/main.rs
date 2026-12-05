use std::collections::HashMap;
use std::fs::File;
use std::hash::Hash;
use std::io::{self, BufRead};
use clap::Parser;
use std::{default, fs, iter};
use std::sync::mpsc::channel;
use std::sync::mpsc::sync_channel;
use std::thread;
use std::sync::{Mutex, LazyLock};
use std::time::{Instant, Duration};

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(
        help = "File"
    )]
    file: String,
}

#[derive(Default)]
struct MutexHash<K,V>{
    data: Mutex<HashMap<K,V>>,
}

fn load_file(name: &str) -> Result<Vec<String>, io::Error> {
    io::BufReader::new(File::open(name)?).lines().collect()
}

static GLOBAL_FREQ: LazyLock<MutexHash<char, usize>> =  LazyLock::new(MutexHash::default);

fn count_chars<S: AsRef<str>>(input: &[S]) -> HashMap<char, usize>{
    let mut hash = HashMap::new();

    for string in input{
        for character in string.as_ref().chars(){
            *hash.entry(character).or_default() += 1;
        }
    }

    hash
}

fn count_chars_parallel_join<S: AsRef<str> + Sync>(input: &[S], n: usize) ->
    HashMap<char, usize>{

        let mut freq = HashMap::default();
        thread::scope(|s|{
            let chunk_size = input.len().div_ceil(n).max(1);
            let mut handles = Vec::new();

            // Spawn all threads
            for chunk in input.chunks(chunk_size) {
                let t = s.spawn(move || {
                    count_chars(chunk)
                });

                handles.push(t);
            }

            // Join all threads
            for t in handles {
                for (c, n) in t.join().unwrap() {
                    *freq.entry(c).or_default() += n;
                }
            }
        });

        freq
    }

fn count_chars_parallel<S: AsRef<str> + Sync>(input: &[S], n: usize) ->
    HashMap<char, usize>{

    let mut freq = HashMap::default();
    let (tx, rx) = sync_channel(5);
    /*if we use a sync channel ther reciever is going to recieve, in the same order that they are sent
    the internal buffer of the sender is bounded, when bugger is fll future send the bock waiting for the bugger to open op*/

    thread::scope(|s|{
        let chunk_size = input.len().div_ceil(n).max(1);
        let iter = input.chunks(chunk_size);


        for chunk in iter {
            let tx_for_thread = tx.clone();
        
            s.spawn(move || {
                let counts = count_chars(chunk);
                tx_for_thread.send(counts).expect("receiver dropped");
            });
        }

        
        drop(tx);

        while let Ok(fr) = rx.recv() {
            for (c, n) in fr {
                *freq.entry(c).or_default() += n;
            }
        }
    });


    freq

}

fn count_chars_parallel_lock<S: AsRef<str> + Sync>(input: &[S], n: usize){
    
    thread::scope(|s|{
        let chunk_size = input.len().div_ceil(n).max(1);
        let iter = input.chunks(chunk_size);

        for chunk in iter {
            s.spawn(move || {
                let counts = count_chars(chunk);
                for (c, u) in counts{
                    *GLOBAL_FREQ.data.lock().unwrap().entry(c).or_default() += u;
                }
            });
        }
    });
}

fn benchmark<S: AsRef<str> + Sync>(input: &[S], n: usize, times: u32) -> Duration {
    let start = Instant::now();
    for _ in 0..times {   // Here times is a u32
        std::hint::black_box(count_chars_parallel(input, n));
    }
    let mean_duration = start.elapsed() / times;
    mean_duration
}

fn benchmark_all<S: AsRef<str> + Sync>(input: &[S], max: usize, times: u32){
    for i in 1..max{
        let duration = benchmark(input, i, times);
        println!("N:{:?}, duration {:?}", i, duration);
    }
}

fn main() -> Result<(), io::Error>{
    let args = Args::parse();
    
    let text =load_file(&args.file)?;
    let freq = count_chars_parallel(&text, 6);
    count_chars_parallel_lock(&text, 4);

    let mut vec: Vec<(char, usize)> = Vec::new();

    for (k,v) in freq{
        vec.push((k,v));
    }

    vec.sort_by_key(|&(_k, v)| v);
    vec.reverse(); 

    println!("Results w join");
    println!("{:?}", &vec[..10]);

    let mut vec: Vec<(char, usize)> = Vec::new();

    for (k,v) in GLOBAL_FREQ.data.lock().unwrap().iter(){
        vec.push((*k,*v));
    }

    vec.sort_by_key(|&(_k, v)| v);
    vec.reverse(); 

    println!("Results w lock");
    println!("{:?}", &vec[..10]);

    benchmark_all(&text, 15, 10);

    Ok(())
}
