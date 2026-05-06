use std::{u8, usize, vec};

use rand::random_range;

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
                let last_str = vars.pop().unwrap();

                quant_string.push_str(format!("{}", vars.get(0).unwrap()).as_str());
                vars.remove(0);
                for sub in vars {
                    quant_string.push_str(format!(", {}", sub).as_str());
                }

                quant_string.push_str(&last_str);

                if formula.is_some() {
                    quant_string.push_str(format!("; {}", formula.clone().unwrap()).as_str());
                }
                quant_string
            }
            Self::FORALL(vars, formula) => {
                let mut quant_string: String = String::from("forall(");

                let mut vars = vars.clone();
                let last_str = vars.pop().unwrap();

                quant_string.push_str(format!("{}", vars.get(0).unwrap()).as_str());
                vars.remove(0);
                for sub in vars {
                    quant_string.push_str(format!(", {}", sub).as_str());
                }

                quant_string.push_str(&last_str);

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
        let mut toReturn = if self.name.is_some() {
            String::from(format!("{} =", self.name.clone().unwrap()))
        } else {
            String::new()
        };
        toReturn.push_str(self.formula.to_string().as_str());
        toReturn
    }
}

pub struct Formula {
    quant: Vec<SubFormula>,
    output: FormulaFormat,
    formula: Vec<SubFormula>,
    var_size: u16,
    form_size: u16,
    value: bool,
}

impl Formula {
    pub fn new() -> Self {
        Self {
            quant: vec![],
            output: FormulaFormat::OUTPUT("g1".to_string()),
            formula: vec![],
            var_size: 0,
            form_size: 0,
            value: false,
        }
    }

    pub fn to_string(&mut self) -> String {
        let mut to_return = String::from("#QCIR-14\n");

        for q in &self.quant {
            to_return.push_str(q.to_string().as_str());
            to_return.push('\n');
        }

        self.output = FormulaFormat::OUTPUT(format!("g{}", self.form_size+1));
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
        self.form_size = 1;
    }
    pub fn set_output(&mut self, output: String) {
        self.output = FormulaFormat::OUTPUT(output);
    }

    pub fn add_random_sub_formula(&mut self) {}

    fn get_random_FormulaFormat() -> FormulaFormat {
        let choice: u8 = random_range(0..=3);

        match choice {
            0 => FormulaFormat::AND(vec!["v1".to_string()]),
            1 => FormulaFormat::XOR("v1".to_string(), "v2".to_string()),
            2 => FormulaFormat::OR(vec!["v1".to_string()]),
            3..=u8::MAX => FormulaFormat::ITE("v1".to_string(), "v2".to_string(), "v3".to_string()),
        }
    }

    pub fn eq_transform(&mut self, changes: usize) {
        for _ in 0..=changes {
            let choice: usize = random_range(0..3);

            match choice {
                0 => {} //demorgan
                1 => {} // double negation
                2 => {} //distributive law
                3 => {
                    let var1 = format!("v{}", self.var_size + 1);
                    let var2 = format!("-v{}", self.var_size + 1);
                    let form_name = format!("g{}", self.form_size + 1);
                    let prev_form_name = format!("g{}", self.form_size);
                    let formula: SubFormula = SubFormula {
                        name: Some(form_name.clone()),
                        formula: FormulaFormat::OR(vec![var1, var2]),
                    };
                    let or: SubFormula = SubFormula {
                        name: Some(format!("g{}", self.form_size + 2)),
                        formula: FormulaFormat::AND(vec![form_name, prev_form_name]),
                    };
                    self.formula.push(formula);
                    self.formula.push(or);
                    self.var_size += 1;
                    self.form_size += 2;
                } //add AND tautology
                4.. => {
                    let var1 = format!("v{}", self.var_size + 1);
                    let var2 = format!("-v{}", self.var_size + 1);
                    let form_name = format!("g{}", self.form_size + 1);
                    let prev_form_name = format!("g{}", self.form_size);
                    let formula: SubFormula = SubFormula {
                        name: Some(form_name.clone()),
                        formula: FormulaFormat::AND(vec![var1, var2]),
                    };
                    let or: SubFormula = SubFormula {
                        name: Some(format!("g{}", self.form_size + 2)),
                        formula: FormulaFormat::OR(vec![form_name, prev_form_name]),
                    };
                    self.formula.push(formula);
                    self.formula.push(or);
                    self.var_size = self.var_size + 1;
                    self.form_size = self.form_size + 2;
                } //add OR contradiction
            }
        }
    }
    pub fn add_formula_tautology(&mut self) {
        let var1 = format!("v{}", self.var_size + 1);
        let var2 = format!("-v{}", self.var_size + 1);
        let form_name = format!("g{}", self.form_size + 1);
        let prev_form_name = format!("g{}", self.form_size);
        let formula: SubFormula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::AND(vec![var1, var2]),
        };
        let or: SubFormula = SubFormula {
            name: Some(format!("g{}", self.form_size + 2)),
            formula: FormulaFormat::OR(vec![form_name, prev_form_name]),
        };
        self.formula.push(formula);
        self.formula.push(or);
        self.var_size = self.var_size + 1;
        self.form_size = self.var_size + 2;
    }

    pub fn add_formula_contradiction(&mut self) {
        let var1 = format!("v{}", self.var_size + 1);
        let var2 = format!("-v{}", self.var_size + 1);
        let form_name = format!("g{}", self.form_size + 1);
        let prev_form_name = format!("g{}", self.form_size);
        let formula: SubFormula = SubFormula {
            name: Some(form_name.clone()),
            formula: FormulaFormat::AND(vec![var1, var2]),
        };
        let or: SubFormula = SubFormula {
            name: Some(format!("g{}", self.form_size + 2)),
            formula: FormulaFormat::OR(vec![form_name, prev_form_name]),
        };
        self.formula.push(formula);
        self.formula.push(or);
        self.var_size = self.var_size + 1;
        self.form_size = self.var_size + 2;
    }
}

fn generate_subformula(name: String) -> SubFormula {
    let mut to_return: SubFormula = SubFormula::new(name);

    to_return.add_formula(FormulaFormat::XOR("v1".to_string(), "v2".to_string()));

    to_return
}

fn main() {
    let mut form: Formula = Formula::new();

    let f = generate_subformula("g0".to_string());
    form.add_formula(f);

    form.add_formula_tautology();
    form.add_formula_contradiction();

    println!("{}[2J\n{}", 27 as char ,form.to_string());
}
