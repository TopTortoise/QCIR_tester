mod fomula;
use fomula::*;
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::Thread;
use std::time::Instant;
use std::{env, fs, io, thread, vec};

fn generate_subformula(name: String) -> SubFormula {
    let mut to_return: SubFormula = SubFormula::new(name);

    to_return.add_formula(FormulaFormat::XOR("v1".to_string(), "-v2".to_string()));

    to_return
}

fn generate_formulas(amount: usize, seed: [u8; 32], threads: usize) {
    //1. generate first formula
    let start = Instant::now();
    let mut form: Formula = Formula::new(seed);

    let first_formula = generate_subformula("g0".into()); //TODO: make this more divers
    form.add_quant(SubFormula {
        name: Some("g0".into()),
        formula: FormulaFormat::EXISTS(vec!["v1".into(), "v2".into()], None),
    });

    form.add_formula(first_formula);
    form.var_size += 2;

    println!("generated formula:\n\n {}", form.to_string());
    //2. get output and save it
    let _ = fs::remove_dir_all("build");
    let _ = fs::create_dir("build");
    let output = execute_and_read(&mut form, "form0.txt".to_string()).unwrap();
    println!("{:#?}", output);
    let result: String = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .to_string();

    if result == "SAT" {
        form.value = true;
    } else {
        form.value = false;
    }

    let total_exe: usize = amount;
    let stop = Arc::new(AtomicBool::new(false));
    let handles: Vec<_> = (0..threads)
        .map(|thread_id| {
            let stop = Arc::clone(&stop);
            let mut form_clone = form.clone(seed);

            thread::spawn(move || -> Result<bool, String> {
                let mut counter = thread_id;
                let mut answer = form_clone.value;

                for _ in 0..thread_id + 1 {
                    form_clone.add_eq_transform(0);
                }

                while answer == form_clone.value && counter < total_exe {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let output = execute_and_read(
                        &mut form_clone,
                        format!("form{}_{}.txt", thread_id, counter), //extra thread security
                    )
                    .map_err(|e| format!("Thread {thread_id}: {e}"))?;

                    let stdout = String::from_utf8(output.stdout)
                        .map_err(|e| format!("Thread {thread_id}: invalid UTF-8: {e}"))?;

                    let result = stdout
                        .lines()
                        .last()
                        .ok_or_else(|| format!("Thread {thread_id}: empty output"))?;

                    println!("thread {thread_id}: {result}");

                    answer = match result {
                        "SAT" => true,
                        "UNSAT" => false,
                        other => {
                            return Err(format!(
                                "Thread {thread_id}: unexpected solver result: {other}"
                            ));
                        }
                    };

                    if answer != form_clone.value {
                        stop.store(true, Ordering::Relaxed);
                        break;
                    }

                    counter += threads;

                    for _ in 0..threads {
                        form_clone.add_eq_transform(0);
                    }
                }

                Ok(answer)
            })
        })
        .collect();

    // let results: Vec<_> = handles.into_iter().map(|handle| handle.join()).collect();
    let mut answer = form.value;
    let mut errors: Vec<String> = Vec::new();

    for (thread_id, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(result)) => {
                println!("Thread {thread_id} completed: {result}");

                if result != form.value {
                    answer = result;
                }
            }

            Ok(Err(err)) => {
                let message = format!("Thread {thread_id} returned an error: {err}");
                eprintln!("{message}");
                errors.push(message);
            }

            Err(payload) => {
                let message = if let Some(s) = payload.downcast_ref::<String>() {
                    s.as_str()
                } else if let Some(s) = payload.downcast_ref::<&str>() {
                    s
                } else {
                    "Unknown panic payload"
                };

                let message = format!("Thread {thread_id} panicked: {message}");
                eprintln!("{message}");
                errors.push(message);
            }
        }
    }

    /* while answer == form.value && counter < total_exe {
        //3. add new formula
        form.add_eq_transform(3);

        let output = execute_and_read(&mut form, format!("form{}.txt", counter + 1));
        // println!("{:#?}",output);
        //4. compare with first output
        let result: String = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .to_string();
        println!("{}", result);

        if result == "SAT" {
            answer = true;
        } else {
            answer = false;
        }
        counter += 1;
    } */
    let elapsed = start.elapsed();
    println!("time elapsed: {}s", elapsed.as_millis() as f64 / 1000.0);
    if answer != form.value {
        println!("error found in form{}.txt", -1);
    } else {
        println!("no error found")
    }
    //5. repeat step 3-4 until error found
}

pub fn execute_and_read(form: &mut Formula, file: String) -> Result<Output, Box<dyn Error>> {
    fs::create_dir_all("build")?;

    let path = format!("build/{}", file);

    {
        let mut file_p = File::create(&path)?;
        file_p.write_all(form.to_string().as_bytes())?;
    }

    let output = Command::new("./qute/qute").arg(&path).output()?;

    Ok(output)
}

use std::fs::File;
use std::io::Write;
use std::process::{Command, Output};

use sha2::{Digest, Sha256};

fn parse_hash(input: &str) -> Result<[u8; 32], String> {
    let hash: [u8; 32] = Sha256::digest(input.as_bytes()).into();
    Ok(hash)
}

fn read_interactive<T>(
    prompt: &str,
    parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;

    parse(input.trim())
}

fn parse_usize(input: &str) -> Result<usize, String> {
    input
        .parse::<usize>()
        .map_err(|e| format!("Invalid usize: {e}"))
}

fn run() -> Result<(usize, [u8; 32], usize), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    let (number, hash, threads): (usize, [u8; 32], usize) =
        if args.first().map(String::as_str) == Some("-i") {
            let number = read_interactive("Enter amount: ", parse_usize)?;

            let hash = read_interactive("Enter seed: ", parse_hash)?;

            let threads = read_interactive("Enter thread_amount: ", parse_usize)?;
            (number, hash, threads)
        } else {
            let mut number = 1;
            let mut threads = 1;
            let mut seed: [u8; 32] = [0; 32];
            match args.len() {
                0 => (number, seed, threads),

                1 => {
                    number = parse_usize(&args[0])?;
                    (number, seed, threads)
                }

                2 => {
                    number = parse_usize(&args[0])?;
                    seed = parse_hash(&args[1])?;

                    (number, seed, threads)
                }
                3 => {
                    number = parse_usize(&args[0])?;
                    seed = parse_hash(&args[1])?;
                    threads = parse_usize(&args[2])?;
                    (number, seed, threads)
                }

                _ => {
                    return Err("Usage: program <amount> <seed>\nOr: program -".to_string());
                }
            }
        };

    Ok((number, hash, threads))
}

fn main() {
    let result = run();

    let (amount, seed, threads) = result.expect("parsing error");

    generate_formulas(amount, seed, threads);
}
