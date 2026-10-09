use std::{fs, usize, vec};

use rand::RngExt;
use rand::SeedableRng;
use rand::random_range;
use rand::rngs::StdRng;

#[derive(Clone)]
pub enum FormulaFormat {
    XOR(String, String),
    ITE(String, String, String),
    AND(Vec<String>),
    OR(Vec<String>),
    OUTPUT(String),
    EXISTS(Vec<String>, Option<String>),
    FORALL(Vec<String>, Option<String>),
    VARIABLE(String),
}

impl FormulaFormat {
    pub fn to_string(&self) -> String {
        match self {
            Self::XOR(left, right) => {
                format!("xor({},{})", left, right)
            }
            Self::ITE(cond, then_branch, else_branch) => {
                format!("ITE({},{},{})", cond, then_branch, else_branch)
            }
            Self::AND(forms) => {
                let mut and_string: String = String::from("and(");
                let mut forms = forms.clone();

                and_string.push_str(format!("{}", forms.get(0).unwrap()).as_str());
                forms.remove(0);
                for sub in forms {
                    and_string.push_str(format!(", {}", sub).as_str());
                }

                and_string.push_str(")");
                and_string
            }
            Self::OR(forms) => {
                let mut and_string: String = String::from("or(");
                let mut forms = forms.clone();

                and_string.push_str(format!("{}", forms.get(0).unwrap()).as_str());
                forms.remove(0);
                for sub in forms {
                    and_string.push_str(format!(", {}", sub).as_str());
                }

                and_string.push_str(")");
                and_string
            }
            Self::OUTPUT(name) => {
                format!("output({})", name)
            }
            Self::EXISTS(vars, formula) => {
                let mut quant_string: String = String::from("exists(");

                let mut vars = vars.clone();
                let vars_len = vars.len();
                let last_str = vars.pop().unwrap();
                if !vars.is_empty() {
                    quant_string.push_str(format!("{}", vars.get(0).unwrap()).as_str());
                    vars.remove(0);
                    for sub in &vars {
                        quant_string.push_str(format!(", {}", sub).as_str());
                    }
                }

                if vars_len > 1 {
                    quant_string.push_str(format!(",{}", &last_str).as_str());
                } else {
                    quant_string.push_str(format!("{}", &last_str).as_str());
                }
                if formula.is_some() {
                    quant_string.push_str(format!("; {}", formula.clone().unwrap()).as_str());
                }
                quant_string.push_str(")");
                quant_string
            }
            Self::FORALL(vars, formula) => {
                let mut quant_string: String = String::from("forall(");

                let mut vars = vars.clone();
                let vars_len = vars.len();
                let last_str = vars.pop().unwrap();
                if !vars.is_empty() {
                    quant_string.push_str(format!("{}", vars.get(0).unwrap()).as_str());
                    vars.remove(0);
                    for sub in &vars {
                        quant_string.push_str(format!(", {}", sub).as_str());
                    }
                }

                if vars_len > 1 {
                    quant_string.push_str(format!(",{}", &last_str).as_str());
                } else {
                    quant_string.push_str(format!("{}", &last_str).as_str());
                }

                if formula.is_some() {
                    quant_string.push_str(format!("; {}", formula.clone().unwrap()).as_str());
                }
                quant_string.push_str(")");
                quant_string
            }
            Self::VARIABLE(name) => name.to_string(),
        }
    }

    pub fn is_quant(&self) -> bool {
        matches!(
            self,
            FormulaFormat::EXISTS(_, _) | FormulaFormat::FORALL(_, _)
        )
    }
}
#[derive(Clone)]
pub struct SubFormula {
    pub name: Option<String>,
    formula: FormulaFormat,
}

impl SubFormula {
    pub fn new(name: String) -> Self {
        Self {
            name: Some(name),
            formula: FormulaFormat::VARIABLE("".to_string()),
        }
    }

    pub fn add_formula(&mut self, form: FormulaFormat) {
        self.formula = form;
    }

    pub fn to_string(&self) -> String {
        let mut to_return = if self.name.is_some() && !self.formula.is_quant() {
            String::from(format!("{} = ", self.name.clone().unwrap()))
        } else {
            String::new()
        };
        to_return.push_str(self.formula.to_string().as_str());
        to_return
    }
}

pub struct Formula {
    quant: Vec<SubFormula>,
    output: FormulaFormat,
    formula: Vec<SubFormula>,
    var_size: u16,
    form_size: u16,
    prev_form: u16,
    value: bool,
    rng: StdRng,
}

impl Formula {
    pub fn new(seed: [u8; 32]) -> Self {
        Self {
            quant: vec![],
            output: FormulaFormat::OUTPUT("g0".to_string()),
            formula: vec![],
            var_size: 0,
            form_size: 0,
            prev_form: 0,
            value: false,
            rng: StdRng::from_seed(seed),
        }
    }

    pub fn to_string(&mut self) -> String {
        let mut to_return = String::from("#QCIR-14\n");

        for q in &self.quant {
            to_return.push_str(q.to_string().as_str());
            to_return.push('\n');
        }

        // self.output = FormulaFormat::OUTPUT(format!("g{}", 2));
        to_return.push_str(&self.output.to_string());
        to_return.push('\n');

        for f in &self.formula {
            to_return.push_str(f.to_string().as_str());
            to_return.push('\n');
        }
        to_return
    }
    pub fn add_quant(&mut self, form: SubFormula) {
        self.quant.push(form);
    }
    pub fn add_formula(&mut self, form: SubFormula) {
        self.formula.push(form);
        self.form_size += 1;
    }
    pub fn insert_formula(&mut self, index: usize, form: SubFormula) {
        self.formula.insert(index, form);
        self.form_size += 1;
    }
    pub fn set_output(&mut self, output: String) {
        self.output = FormulaFormat::OUTPUT(output);
    }

    pub fn add_random_sub_formula(&mut self) {}

    /* fn get_random_formula_format() -> FormulaFormat {
        let choice: u8 = random_range(0..=3);

        match choice {
            0 => FormulaFormat::AND(vec!["v1".to_string()]),
            1 => FormulaFormat::XOR("v1".to_string(), "v2".to_string()),
            2 => FormulaFormat::OR(vec!["v1".to_string()]),
            3..=u8::MAX => FormulaFormat::ITE("v1".to_string(), "v2".to_string(), "v3".to_string()),
        }
    } */

    pub fn add_eq_transform(&mut self, changes: usize) {
        for _ in 0..=changes {
            let choice: u32 = self.rng.random();

            let choice = choice % 4;

            match choice {
                0 => {
                    //demorgan
                    self.add_demorgan();
                    // println!("added demorgan rule");
                }
                1 => {
                    self.add_double_negation();
                    //double negation
                    // println!("added double negation");
                }

                2 => {
                    self.add_formula_tautology();

                    // println!("added tautology");
                } //add AND tautology
                3.. => {
                    self.add_formula_contradiction();
                    // println!("added contradiction");
                } //add OR contradiction
            }
        }
    }

    pub fn add_demorgan(&mut self) {
        let mut form = self.formula.get(0).clone().unwrap();
        let mut index: usize = 0;
        if self.formula.len() <= 1 {
            return;
        }
        while !matches!(form.formula, FormulaFormat::OR(_) | FormulaFormat::AND(_)) {
            index = random_range(1..self.formula.len() - 1); //dont change first formula
            //
            form = self.formula.get(index).clone().unwrap()
        }

        let demorgan_fromula: FormulaFormat = match &form.formula {
            FormulaFormat::AND(vars) => {
                let negated_vars = vars
                    .iter()
                    .map(|var| {
                        if var.starts_with('-') {
                            var.trim_start_matches('-').to_string()
                        } else {
                            format!("-{}", var)
                        }
                    })
                    .collect::<Vec<_>>();
                FormulaFormat::OR(negated_vars)
            }
            FormulaFormat::OR(vars) => {
                let negated_vars = vars
                    .iter()
                    .map(|var| {
                        if var.starts_with('-') {
                            var.trim_start_matches('-').to_string()
                        } else {
                            format!("-{}", var)
                        }
                    })
                    .collect::<Vec<_>>();
                FormulaFormat::AND(negated_vars)
            }
            _ => FormulaFormat::XOR("error".to_string(), "error".to_string()),
        };

        let negated_form = SubFormula {
            name: Some(format!("g{}", self.form_size)),
            formula: demorgan_fromula,
        };

        let outer_negated_form = SubFormula {
            name: Some(format!("g{}", self.form_size + 1)),
            formula: FormulaFormat::OR(vec![
                format!("-g{}", self.form_size),
                format!("-g{}", self.form_size),
            ]),
        };
        self.replace_formula(
            form.name.clone().unwrap(),
            outer_negated_form.name.clone().unwrap(),
        );

        self.insert_formula(index + 1, negated_form);
        self.insert_formula(index + 2, outer_negated_form);
        // self.add_formula(outer_negated_form);
    }

    pub fn add_double_negation(&mut self) {
        //double negation

        let index = if self.formula.len() <= 1 {
            0 as usize
        } else {
            random_range(0..self.formula.len() - 1)
        };
        let formula_name = self
            .formula
            .get(index)
            .clone()
            .unwrap()
            .name
            .clone()
            .unwrap();
        /* println!(
            "formula length is {} and index is {} formula_name is {} \n",
            self.formula.len(),
            index,
            formula_name
        ); */
        let first_form_name = format!("g{}", self.form_size);
        let first_neg = SubFormula {
            name: Some(first_form_name.clone()),
            formula: FormulaFormat::OR(vec![
                format!("-{}", formula_name),
                format!("-{}", formula_name),
            ]),
        };
        let second_form_name = format!("g{}", self.form_size + 1);
        let second_neg = SubFormula {
            name: Some(second_form_name.clone()),
            formula: FormulaFormat::OR(vec![
                format!("-{}", first_form_name),
                format!("-{}", first_form_name),
            ]),
        };
        self.replace_formula(formula_name, second_form_name);
        self.insert_formula(index + 1, first_neg);
        self.insert_formula(index + 2, second_neg);
    }

    fn replace_formula(&mut self, formula_name: String, second_form_name: String) {
        for formula in self.formula.iter_mut() {
            match &mut formula.formula {
                FormulaFormat::VARIABLE(s) => {
                    if *s == formula_name {
                        formula.formula = FormulaFormat::VARIABLE(second_form_name.clone());
                    }
                }
                FormulaFormat::OR(var_vec) => {
                    var_vec.iter_mut().for_each(|v| {
                        if *v == formula_name {
                            *v = second_form_name.clone();
                        } else if *v == format!("-{}", formula_name) {
                            *v = format!("-{}", second_form_name.clone());
                        }
                    });
                }
                FormulaFormat::AND(var_vec) => {
                    var_vec.iter_mut().for_each(|v| {
                        if *v == formula_name {
                            *v = second_form_name.clone();
                        } else if *v == format!("-{}", formula_name) {
                            *v = format!("-{}", second_form_name.clone());
                        }
                    });
                }
                FormulaFormat::OUTPUT(_) => {}
                FormulaFormat::EXISTS(_, _) => {}
                FormulaFormat::FORALL(_, _) => {}
                FormulaFormat::XOR(v1, v2) => {
                    if *v1 == formula_name {
                        *v1 = second_form_name.clone();
                    } else if *v1 == format!("-{}", second_form_name) {
                        *v1 = format!("-{}", second_form_name)
                    }
                    if *v2 == formula_name {
                        *v2 = second_form_name.clone();
                    } else if *v2 == format!("-{}", second_form_name) {
                        *v2 = format!("-{}", second_form_name)
                    }
                }
                FormulaFormat::ITE(v1, v2, v3) => {
                    if *v1 == formula_name {
                        *v1 = second_form_name.clone();
                    } else if *v1 == format!("-{}", second_form_name) {
                        *v1 = format!("-{}", second_form_name)
                    }
                    if *v2 == formula_name {
                        *v2 = second_form_name.clone();
                    } else if *v2 == format!("-{}", second_form_name) {
                        *v2 = format!("-{}", second_form_name)
                    }
                    if *v3 == formula_name {
                        *v3 = second_form_name.clone();
                    } else if *v3 == format!("-{}", second_form_name) {
                        *v3 = format!("-{}", second_form_name)
                    }
                }
            }
        }
    }

    pub fn add_formula_tautology(&mut self) {
        let var1 = format!("v{}", self.var_size + 1);
        self.add_quant(SubFormula {
            name: None,
            formula: FormulaFormat::FORALL(vec![var1.clone()], None),
        });
        let var2 = format!("-v{}", self.var_size + 1);
        let form_name = format!("g{}", self.form_size);
        let prev_form_name = format!("g{}", self.prev_form);
        let formula: SubFormula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::OR(vec![var1, var2]),
        };
        let or: SubFormula = SubFormula {
            name: Some(format!("g{}", self.form_size + 1)),
            formula: FormulaFormat::AND(vec![form_name, prev_form_name]),
        };
        self.add_formula(formula);
        self.add_formula(or);
        // self.formula.push(formula);
        // self.formula.push(or);
        self.var_size = self.var_size + 1;
        // self.form_size = self.form_size + 2;
        self.prev_form = self.form_size - 1;
        // self.output = FormulaFormat::OUTPUT(format!("g{}", self.prev_form));
    }

    pub fn add_formula_contradiction(&mut self) {
        let var1 = format!("v{}", self.var_size + 1);
        self.add_quant(SubFormula {
            name: None,
            formula: FormulaFormat::EXISTS(vec![var1.clone()], None),
        });
        let var2 = format!("-v{}", self.var_size + 1);
        let form_name = format!("g{}", self.form_size);
        let prev_form_name = format!("g{}", self.prev_form);
        let formula: SubFormula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::AND(vec![var1, var2]),
        };
        let or: SubFormula = SubFormula {
            name: Some(format!("g{}", self.form_size + 1)),
            formula: FormulaFormat::OR(vec![form_name, prev_form_name]),
        };
        self.add_formula(formula);
        self.add_formula(or);
        self.var_size = self.var_size + 1;
        // self.form_size = self.form_size + 2;
        self.prev_form = self.form_size - 1;
        self.output = FormulaFormat::OUTPUT(format!("g{}", self.prev_form));
    }
}

fn generate_subformula(name: String) -> SubFormula {
    let mut to_return: SubFormula = SubFormula::new(name);

    to_return.add_formula(FormulaFormat::XOR("v1".to_string(), "-v2".to_string()));

    to_return
}

fn generate_formulas() {
    //1. generate first formula
    let seed = *b"00000000000000000000000000500000";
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

    let total_exe: u32 = 1000;
    let mut counter: u32 = 0;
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
fn main() {
    // form.add_formula_tautology();
    // form.add_formula_contradiction();
    // form.add_double_negation();
    // form.add_double_negation();
    // form.add_double_negation();
    // form.add_formula_contradiction();
    // form.add_formula_tautology();
    // form.add_formula_contradiction();
    // form.add_demorgan();
    // form.add_formula_contradiction(); */
    generate_formulas();
}
