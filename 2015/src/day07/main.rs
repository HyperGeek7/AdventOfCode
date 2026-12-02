use anyhow::Result;
use std::{collections::HashMap, fs, path::absolute};

#[derive(Clone)]
enum Operation {
    And { operands: (String, String) },
    Or { operands: (String, String) },
    LShift { gate: String, amount: u32 },
    RShift { gate: String, amount: u32 },
    Not { gate: String },
    Constant { gate: Option<String> },
}

#[derive(Clone)]
struct Gate {
    operation: Operation,
    output: Option<u16>,
}

fn part2(gates: &mut HashMap<String, Gate>, b_override: u16) -> Result<u16> {
    gates.insert("b".to_string(), Gate {
        operation: Operation::Constant { gate: None },
        output: Some(b_override),
    });

    part1(gates)
}

fn part1(gates: &mut HashMap<String, Gate>) -> Result<u16> {
    let mut changed = true;
    while changed {
        changed = false;
        let this_pass_updates: Vec<(String, Gate)> = gates
            .iter()
            .filter(|(_name, gate)| gate.output.is_none())
            .map(|(name, gate)| (name.clone(), gate.clone()))
            .collect();
        for (name, gate) in this_pass_updates {
            match &gate.operation {
                Operation::And { operands: (x, y) } => {
                    let x_arg = {
                        if let Ok(parsed_x) = x.parse() {
                            Some(parsed_x)
                        }
                        else {
                            gates.get(x).unwrap().output
                        }
                    };

                    let y_arg = {
                        if let Ok(parsed_y) = y.parse() {
                            Some(parsed_y)
                        }
                        else {
                            gates.get(y).unwrap().output
                        }
                    };
                    
                    if let Some(x_out) = x_arg {
                        if let Some(y_out) = y_arg {
                            gates.get_mut(&name).unwrap().output = Some(x_out & y_out);
                            changed = true;
                        }
                    }
                }
                Operation::Or { operands: (x, y) } => {
                    let x_arg = {
                        if let Ok(parsed_x) = x.parse() {
                            Some(parsed_x)
                        }
                        else {
                            gates.get(x).unwrap().output
                        }
                    };

                    let y_arg = {
                        if let Ok(parsed_y) = y.parse() {
                            Some(parsed_y)
                        }
                        else {
                            gates.get(y).unwrap().output
                        }
                    };

                    if let Some(x_out) = x_arg {
                        if let Some(y_out) = y_arg {
                            gates.get_mut(&name).unwrap().output = Some(x_out | y_out);
                            changed = true;
                        }
                    }
                }
                Operation::LShift { gate, amount } => {
                    let x_arg = {
                        if let Ok(parsed_x) = gate.parse() {
                            Some(parsed_x)
                        }
                        else {
                            gates.get(gate).unwrap().output
                        }
                    };
                    if let Some(x_out) = x_arg {
                        gates.get_mut(&name).unwrap().output = Some(x_out << amount);
                        changed = true;
                    }
                }
                Operation::RShift { gate, amount } => {
                    let x_arg = {
                        if let Ok(parsed_x) = gate.parse() {
                            Some(parsed_x)
                        }
                        else {
                            gates.get(gate).unwrap().output
                        }
                    };
                    if let Some(x_out) = x_arg {
                        gates.get_mut(&name).unwrap().output = Some(x_out >> amount);
                        changed = true;
                    }
                }
                Operation::Not { gate } => {
                    let x_arg = {
                        if let Ok(parsed_x) = gate.parse() {
                            Some(parsed_x)
                        }
                        else {
                            gates.get(gate).unwrap().output
                        }
                    };
                    if let Some(x_out) = x_arg {
                        gates.get_mut(&name).unwrap().output = Some(!x_out);
                        changed = true;
                    }
                }
                Operation::Constant {gate} => {
                    if let Some(gate) = gate {
                        if let Some(x_out) = gates.get(gate).unwrap().output {
                            gates.get_mut(&name).unwrap().output = Some(x_out);
                            changed = true;
                        }
                    }
                }
            }
        }
    }

    //for (name, gate) in gates.iter() {
    //    println!("{}: {}", name, gate.output.unwrap_or(0));
    //}

    Ok(gates.get("a").unwrap().output.unwrap())
}

fn make_gates(lines: &Vec<&str>) -> Result<HashMap<String, Gate>> {
    let mut gates = HashMap::new();

    for line in lines {
        let mut io_split = line.split(" -> ");
        let input = io_split.next().unwrap();
        let gate_name = io_split.next().unwrap().to_string();

        if input.contains("AND") {
            let mut operands = input.split(" AND ");
            gates.insert(
                gate_name.clone(),
                Gate {
                    operation: Operation::And {
                        operands: (
                            operands.next().unwrap().to_string(),
                            operands.next().unwrap().to_string(),
                        ),
                    },
                    output: None,
                },
            );
        } else if input.contains("OR") {
            let mut operands = input.split(" OR ");
            gates.insert(
                gate_name.to_string(),
                Gate {
                    operation: Operation::Or {
                        operands: (
                            operands.next().unwrap().to_string(),
                            operands.next().unwrap().to_string(),
                        ),
                    },
                    output: None,
                },
            );
        } else if input.contains("LSHIFT") {
            let mut operands = input.split(" LSHIFT ");
            gates.insert(
                gate_name.to_string(),
                Gate {
                    operation: Operation::LShift {
                        gate: operands.next().unwrap().to_string(),
                        amount: operands.next().unwrap().parse()?,
                    },
                    output: None,
                },
            );
        } else if input.contains("RSHIFT") {
            let mut operands = input.split(" RSHIFT ");
            gates.insert(
                gate_name.to_string(),
                Gate {
                    operation: Operation::RShift {
                        gate: operands.next().unwrap().to_string(),
                        amount: operands.next().unwrap().parse()?,
                    },
                    output: None,
                },
            );
        } else if input.contains("NOT") {
            gates.insert(
                gate_name.to_string(),
                Gate {
                    operation: Operation::Not {
                        gate: input.replace("NOT ", ""),
                    },
                    output: None,
                },
            );
        } else {
            if let Ok(const_input) = input.parse() {
                gates.insert(
                    gate_name.to_string(),
                    Gate {
                        operation: Operation::Constant {gate: None},
                        output: Some(const_input),
                    },
                );
            }
            else {
                gates.insert(
                    gate_name.to_string(),
                    Gate {
                        operation: Operation::Constant {gate: Some(input.to_string())},
                        output: None,
                    },
                );
            }
        }
    }

    Ok(gates)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day07.txt")?)?;
    let lines: Vec<&str> = input.split_terminator('\n').collect();
    let mut gates = make_gates(&lines)?;
    let part1_out = part1(&mut gates.clone())?;
    println!("{}", part1_out);
    println!("{}", part2(&mut gates, part1_out)?);

    Ok(())
}
