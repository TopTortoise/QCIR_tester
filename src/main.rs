mod fomula;
use fomula::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::env::args;
use std::error::Error;
use std::fmt::format;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use std::{env, fs, io, isize, thread, usize};

static RANDO: OnceLock<Mutex<StdRng>> = OnceLock::new();

fn init_rng(seed: [u8; 32]) {
    RANDO.get_or_init(|| Mutex::new(StdRng::from_seed(seed)));
}

fn generate_subformula(name: String) -> SubFormula {
    let mut to_return: SubFormula = SubFormula::new(name);

    let mut rng = RANDO.get().expect("RNG not initialized").lock().unwrap();
    let num = rng.random_range(2..10);
    let mut variables: Vec<String> = Vec::with_capacity(num);
    for i in 0..num {
        if rng.random_bool(0.5) {
            variables.push(format!("v{}", i));
        } else {
            variables.push(format!("-v{}", i));
        }
    }

    to_return.add_formula(FormulaFormat::AND(variables));

    to_return
}

fn generate_formulas(
    amount: usize,
    seed_num: String,
    seed: [u8; 32],
    threads: usize,
    no_vars: usize,
) {
    //1. generate first formula
    let mut form: Formula = Formula::new(seed);

    let first_formula = generate_subformula("g0".into()); //TODO: make this more divers

    let norm_form = first_formula.formula.get_vars();
    form.add_quant(SubFormula {
        name: Some("g0".into()),
        formula: FormulaFormat::EXISTS(norm_form, None),
    });

    form.var_size += first_formula.formula.get_var_len();
    form.add_formula(first_formula);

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
    let start = Instant::now();
    let handles: Vec<_> = (0..threads)
        .map(|thread_id| {
            let stop = Arc::clone(&stop);
            let mut form_clone = form.clone(seed);

            thread::spawn(move || -> Result<(bool, Formula), String> {
                let mut counter = thread_id;
                let mut answer = form_clone.value;
                // let mut invalids = 0;
                // let mut valids = 0;

                for _ in 0..thread_id + 1 {
                    form_clone.add_eq_transform(0, no_vars);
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

                    form_clone.name = format!("form{}_{}.txt", thread_id, counter).to_string();

                    // println!("{:#?}", output);
                    let stdout = String::from_utf8(output.stdout)
                        .map_err(|e| format!("Thread {thread_id}: invalid UTF-8: {e}"))?;

                    let result = stdout
                        .lines()
                        .last()
                        .ok_or_else(|| format!("Thread {thread_id}: empty output"))?;

                    // println!("thread {thread_id}: {result}");

                    answer = match result {
                        "SAT" => true,
                        "UNSAT" => false,
                        other => {
                            return Err(format!(
                                "Thread {thread_id} file {}: unexpected solver result: {other}",
                                format!("form{}_{}.txt", thread_id, counter)
                            ));
                        }
                    };

                    if answer != form_clone.value {
                        form_clone
                            .wrong_formulas
                            .push(format!("form{}_{}.txt", thread_id, counter).to_string());
                        // stop.store(true, Ordering::Relaxed);
                        // break;
                    }

                    counter += threads;

                    for _ in 0..threads {
                        form_clone.add_eq_transform(0, no_vars);
                    }
                }

                Ok((answer, form_clone))
            })
        })
        .collect();

    // let results: Vec<_> = handles.into_iter().map(|handle| handle.join()).collect();
    let mut errors: Vec<String> = Vec::new();
    let mut formulas: Vec<Formula> = Vec::new();
    let mut last_form: Formula = form.clone(seed);
    for (thread_id, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok((result, formula_clone))) => {
                println!("Thread {thread_id} completed: {result}");

                if result != form.value {
                    println!("found error");
                }
                if thread_id == threads - 1 {
                    last_form = formula_clone.clone(seed);
                }
                formulas.push(formula_clone);
            }

            Ok(Err(err)) => {
                let message = format!("Thread {thread_id} returned an error: {err}");
                // eprintln!("{message}");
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
                // eprintln!("{message}");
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
            .lines().map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<String>>();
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
    let all_wrong_formulas: Vec<_> = formulas
        .iter()
        .flat_map(|formula| formula.wrong_formulas.clone())
        .collect();

    let wrong_count = all_wrong_formulas.len();
    if let Some(formula) = formulas.iter().find(|f| f.value != form.value) {
        println!("Wrong formula in file: {}", formula.name);
    } else {
        println!("no error found")
    }
    println!("metrics: \n");
    println!("time elapsed: {}s", elapsed.as_millis() as f64 / 1000.0);

    println!(
        "tested: {amount} formulas with seed \"{seed_num}\" and with maximum of {no_vars} variables"
    );

    let mut or_count = 0;
    let mut and_count = 0;
    let mut xor_count = 0;
    let mut ite_count = 0;

    last_form
        .formula
        .iter()
        .for_each(|item| match item.formula {
            FormulaFormat::OR(_) => or_count += 1,
            FormulaFormat::AND(_) => and_count += 1,
            FormulaFormat::XOR(_, _) => xor_count += 1,
            FormulaFormat::ITE(_, _, _) => ite_count += 1,
            _ => (),
        });

    println!(
        " OR statements: {or_count}\n AND statements: {and_count}\n XOR statements: {xor_count}\n ITE statements: {ite_count} \n"
    );
    println!("coverage formulas (total - wrong)/(total): {}/{total_exe} ({:.1}%)",total_exe-wrong_count, (total_exe-wrong_count)/total_exe * 100);
    println!("issue density (wrong formulas)/(total formulas): {}/{total_exe} ({:.1}%)",wrong_count, (wrong_count)/total_exe * 100);

    if wrong_count > 0 {
        println!("wrong fromula files:");
        all_wrong_formulas.iter().for_each(|f| println!("{f}"));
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

use rand::Rng;
use sha2::{Digest, Sha256};

fn parse_hash(input: &str) -> Result<([u8; 32], String), String> {
    let num: String;
    let hash: [u8; 32] = if input.is_empty() {
        let input = rand::rng().next_u64() as isize;
        num = input.to_string();
        Sha256::digest(input.to_string().as_bytes()).into()
    } else {
        num = input.to_string();
        Sha256::digest(input.as_bytes()).into()
    };
    Ok((hash, num))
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

fn parse_isize(input: &str) -> Result<isize, String> {
    input
        .parse::<isize>()
        .map_err(|e| format!("Invalid usize: {e}"))
}

fn run() -> Result<(usize, String, [u8; 32], usize, usize), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        return Err("Usage:
  program [amount] [seed] [threads] [max_vars]
  program -i

Run with -i for interactive input.
Defaults: amount=1, threads=1, max_vars=10."
            .to_string());
    }

    let (number, hash, seed_num, threads, no_vars): (usize, [u8; 32], String, usize, usize) =
        if args.first().map(String::as_str) == Some("-i") {
            let number = read_interactive("Enter amount: ", parse_usize)?;

            let (hash, seed_num) = read_interactive("Enter seed: ", parse_hash)?;

            let threads = read_interactive("Enter thread_amount: ", parse_usize)?;
            let no_vars = read_interactive("Enter max_var amount: ", parse_usize)?;
            (number, hash, seed_num, threads, no_vars)
        } else {
            let mut number = 1;
            let mut threads = 1;
            let mut no_vars = 10;
            let mut seed: [u8; 32] = [0; 32];
            let mut seed_num: String = "0".to_string();
            match args.len() {
                0 => (number, seed, seed_num, threads, no_vars),

                1 => {
                    number = parse_usize(&args[0])?;
                    (number, seed, seed_num, threads, no_vars)
                }

                2 => {
                    number = parse_usize(&args[0])?;
                    (seed, seed_num) = parse_hash(&args[1])?;

                    (number, seed, seed_num, threads, no_vars)
                }
                3 => {
                    number = parse_usize(&args[0])?;
                    (seed, seed_num) = parse_hash(&args[1])?;
                    threads = parse_usize(&args[2])?;
                    (number, seed, seed_num, threads, no_vars)
                }

                4 => {
                    number = parse_usize(&args[0])?;
                    (seed, seed_num) = parse_hash(&args[1])?;
                    threads = parse_usize(&args[2])?;
                    no_vars = parse_usize(&args[3])?;
                    (number, seed, seed_num, threads, no_vars)
                }

                _ => {
                    return Err("Usage: program <amount> <seed>\nOr: program -".to_string());
                }
            }
        };

    let seed_num = if args.len() >= 2 {
        args.get(1).unwrap().to_string()
    } else {
        seed_num
    };
    Ok((number, seed_num, hash, threads, no_vars))
}

fn main() {
    let result = run();

    if result.is_err() {
        result.inspect_err(|e| println!("{e}"));
    } else {
        let (amount, seed_num, seed, threads, no_vars) = result.expect("parsing error");
        init_rng(seed);

        generate_formulas(amount, seed_num, seed, threads, no_vars);
    }
}
