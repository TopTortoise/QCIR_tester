use std::collections::HashSet;
use std::usize;
use std::vec;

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
    pub fn get_vars(&self) -> Vec<String> {
        match self {
            Self::XOR(a, b) => vec![a.to_string(), b.to_string()],
            Self::ITE(a, b, c) => vec![a.to_string(), b.to_string(), c.to_string()],
            Self::EXISTS(vars, _) | Self::FORALL(vars, _) | Self::AND(vars) | Self::OR(vars) => {
                vars.iter()
                    .map(|var| var.strip_prefix('-').unwrap_or(var).to_string())
                    .collect::<Vec<String>>()
            }
            Self::OUTPUT(var) | FormulaFormat::VARIABLE(var) => vec![var.to_string()],
        }
    }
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

    pub fn get_var_len(&self) -> usize {
        match self {
            Self::AND(vars) | Self::OR(vars) => {
                let mut seen = HashSet::new();
                vars.iter()
                    .filter(|var| {
                        let normalized = var.strip_prefix('-').unwrap_or(var.as_str());
                        seen.insert(normalized)
                    })
                    .count()
            }
            Self::XOR(v1, v2) => {
                let v1 = v1.strip_prefix('-').unwrap_or(v1);
                let v2 = v2.strip_prefix('-').unwrap_or(v2);
                if v1.eq(v2) { 1 } else { 2 }
            }
            Self::ITE(v1, v2, v3) => {
                let v1 = v1.strip_prefix('-').unwrap_or(v1);
                let v2 = v2.strip_prefix('-').unwrap_or(v2);
                let v3 = v3.strip_prefix('-').unwrap_or(v3);
                if v1.eq(v2) {
                    if v1.eq(v3) { 1 } else { 2 }
                } else {
                    if v1.eq(v3) || v2.eq(v3) { 2 } else { 3 }
                }
            }
            Self::VARIABLE(_) | Self::OUTPUT(_) => 1,
            Self::EXISTS(vars, _) | Self::FORALL(vars, _) => vars.iter().count(),
        }
    }
}
#[derive(Clone)]
pub struct SubFormula {
    pub name: Option<String>,
    pub formula: FormulaFormat,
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
    pub name : String,
    pub quant: Vec<SubFormula>,
    pub output: FormulaFormat,
    pub formula: Vec<SubFormula>,
    pub wrong_formulas: Vec<String>,
    pub var_size: usize,
    pub form_size: usize,
    pub prev_form: usize,
    pub value: bool,
    pub rng: StdRng,
}

impl Formula {
    pub fn new(seed: [u8; 32]) -> Self {
        Self {
            name: String::new(),
            quant: vec![],
            output: FormulaFormat::OUTPUT("g0".to_string()),
            formula: vec![],
            wrong_formulas: vec![],
            var_size: 0,
            form_size: 0,
            prev_form: 0,
            value: false,
            rng: StdRng::from_seed(seed),
        }
    }
    pub fn clone(&self, seed: [u8; 32]) -> Self {
        Self {
            name: self.name.clone(),
            quant: self.quant.clone(),
            output: self.output.clone(),
            formula: self.formula.clone(),
            wrong_formulas: self.wrong_formulas.clone(),
            var_size: self.var_size,
            form_size: self.form_size,
            prev_form: self.prev_form,
            value: self.value,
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

    pub fn add_eq_transform(&mut self, changes: usize, no_vars: usize) {
        for _ in 0..=changes {
            let choice: u32 = self.rng.random();

            let choice = choice % 5;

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
                    self.add_formula_tautology(no_vars);

                    // println!("added tautology");
                } //add AND tautology
                3 => {
                    self.add_formula_contradiction(no_vars);
                    // println!("added contradiction");
                } //add OR contradiction
                4.. => self.add_complex(),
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
            index = self.rng.random_range(1..self.formula.len() - 1); //dont change first formula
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
            self.rng.random_range(0..self.formula.len() - 1)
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

    pub fn add_complex(&mut self) {
        let var1 = format!("v{}", self.var_size + 1);
        let var2 = format!("v{}", self.var_size + 2);
        let q = SubFormula {
            name: None,
            formula: FormulaFormat::FORALL(vec![var1.clone(), var2.clone()], None),
        };
        self.add_quant(q);
        let form = FormulaFormat::XOR(var1, var2);
        let form_name = format!("g{}", self.form_size);
        let neg_form_name = format!("-g{}", self.form_size);
        let prev_form_name = format!("g{}", self.prev_form);

        let formula: SubFormula = SubFormula {
            name: Some(form_name.clone()),
            formula: form,
        };

        self.add_formula(formula);

        let form = FormulaFormat::AND(vec![prev_form_name.clone(), form_name]);
        let neg_form = FormulaFormat::AND(vec![prev_form_name, neg_form_name]);

        let form_name_1 = format!("g{}", self.form_size);
        let formula: SubFormula = SubFormula {
            name: Some(form_name_1.clone()),
            formula: form,
        };
        self.add_formula(formula);
        let form_name_2 = format!("g{}", self.form_size);
        let formula: SubFormula = SubFormula {
            name: Some(form_name_2.clone()),
            formula: neg_form,
        };
        self.add_formula(formula);
        let form_name_3 = format!("g{}", self.form_size);
        let formula: SubFormula = SubFormula {
            name: Some(form_name_3.clone()),
            formula: FormulaFormat::OR(vec![form_name_1, form_name_2]),
        };
        self.add_formula(formula);
        self.var_size = self.var_size + 2;
        self.prev_form = self.form_size - 1;
    }

    pub fn add_formula_tautology(&mut self, amount: usize) {
        let no_vars = self.rng.random_range(1..amount);

        let vars: Vec<String> = (1..=amount)
            .map(|i| format!("v{}", self.var_size + i))
            .collect();

        let literals: Vec<String> = vars
            .iter()
            .flat_map(|var| [var.clone(), format!("-{var}")])
            .collect();

        self.add_quant(SubFormula {
            name: None,
            formula: FormulaFormat::FORALL(vars, None),
        });

        let form_name = format!("g{}", self.form_size);
        let prev_form_name = format!("g{}", self.prev_form);

        let formula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::OR(literals),
        };

        let combined = SubFormula {
            name: Some(format!("g{}", self.form_size + 1)),
            formula: FormulaFormat::AND(vec![form_name, prev_form_name]),
        };

        self.add_formula(formula);
        self.add_formula(combined);

        self.var_size += amount;
        self.prev_form = self.form_size - 1;
    }

    pub fn add_formula_contradiction(&mut self, amount: usize) {
        let vars: Vec<String> = (1..=amount)
            .map(|i| format!("v{}", self.var_size + i))
            .collect();

        let literals: Vec<String> = vars
            .iter()
            .flat_map(|var| [var.clone(), format!("-{var}")])
            .collect();

        self.add_quant(SubFormula {
            name: None,
            formula: FormulaFormat::EXISTS(vars, None),
        });

        let form_name = format!("g{}", self.form_size);
        let prev_form_name = format!("g{}", self.prev_form);

        let formula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::AND(literals),
        };

        let or = SubFormula {
            name: Some(format!("g{}", self.form_size + 1)),
            formula: FormulaFormat::OR(vec![form_name, prev_form_name]),
        };

        self.add_formula(formula);
        self.add_formula(or);

        self.var_size += amount;
        self.prev_form = self.form_size - 1;
        self.output = FormulaFormat::OUTPUT(format!("g{}", self.prev_form));
    }
}
