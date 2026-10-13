mod fomula;
use fomula::*;
use std::{env, fs, io, vec};
use std::time::Instant;

fn generate_subformula(name: String) -> SubFormula {
    let mut to_return: SubFormula = SubFormula::new(name);

    to_return.add_formula(FormulaFormat::XOR("v1".to_string(), "-v2".to_string()));

    to_return
}

fn generate_formulas(amount: usize, seed: [u8;32]) {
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
    //2. get output adn save it
    fs::create_dir("build");
    let output = execute_and_read(&mut form, "form0.txt".to_string());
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
    let mut counter: usize = 0;
    let mut answer: bool = form.value;
    while answer == form.value && counter < total_exe {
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
    }
    let elapsed = start.elapsed();
    println!("time elapsed: {}s",elapsed.as_millis() as f64/1000.0);
    if answer != form.value {
        println!("error found in form{}.txt", counter);
        let output = execute_and_read(&mut form, format!("form{}.txt", counter));
    } else {
        println!("no error found")
    }
    //5. repeat step 3-4 until error found
}

pub fn execute_and_read(form: &mut Formula, file: String) -> Output {
    let path = format!("build/{}", file);

    let mut file_p = File::create(path.clone()).unwrap();

    let res = file_p.write_all(&form.to_string().as_bytes());

    Command::new("./qute/qute")
        .arg(path)
        .output()
        .expect("failed to execute command")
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

fn parse_usize(input: &str) -> result<usize, string> {
    input
        .parse::<usize>()
        .map_err(|e| format!("Invalid usize: {e}"))
}



fn run() -> Result<(usize, [u8;32]), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    let (number, hash): (usize, [u8; 32]) =
        if args.first().map(String::as_str) == Some("--interact") {
            let number =
                read_interactive("Enter usize: ", parse_usize)?;

            let hash =
                read_interactive("Enter 32-byte hex value: ", parse_hash)?;

            (number, hash)
        } else {
            if args.len() != 2 {
                return Err(
                    "Usage: program <usize> <64-char-hex>\n\
                     Or: program --interact"
                        .to_string(),
                );
            }

            let number = parse_usize(&args[0])?;
            let hash = parse_hash(&args[1])?;

            (number, hash)
        };

    // Use your parameters here.
    println!("Number: {number}");
    println!("Hash bytes: {hash:?}");

    Ok((number, hash))
}

fn main() {


    let result = run();

    let (amount, seed) = result.expect("parsing error");



    generate_formulas(amount, seed);
}
