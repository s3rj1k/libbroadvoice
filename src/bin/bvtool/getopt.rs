//! Command-line options as glibc's getopt_long reads them: short options
//! (clustered, `-k7` or `-k 7`), long options (`--codec 32`,
//! `--codec=32`, or any unambiguous prefix, `--cod 32`), options and
//! operands in any order, and `--` ending the options.

/// An option
pub struct Opt {
    pub long: &'static str,
    /// The short option, if any
    pub short: Option<char>,
    pub has_arg: bool,
}

/// What the command line holds, in order
#[derive(Debug, PartialEq)]
pub enum Item {
    /// The option (its index in the table) and its argument
    Opt(usize, Option<String>),
    /// A bad option, with glibc's message
    Error(String),
}

/// Parse `args` (without the program name and command): the options, in
/// order, and the operands
pub fn parse(args: &[String], opts: &[Opt]) -> (Vec<Item>, Vec<String>) {
    let mut items = Vec::new();
    let mut operands = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if arg == "--" {
            operands.extend(args[i..].iter().cloned());
            break;
        }
        if let Some(body) = arg.strip_prefix("--") {
            let (name, value) = match body.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (body, None),
            };
            let found = match opts.iter().position(|o| o.long == name) {
                Some(k) => Ok(k),
                None => {
                    let matches: Vec<usize> = (0..opts.len())
                        .filter(|&k| opts[k].long.starts_with(name))
                        .collect();
                    match matches.as_slice() {
                        [k] => Ok(*k),
                        [] => Err(format!("unrecognized option '--{name}'")),
                        _ => {
                            let all: Vec<String> = matches
                                .iter()
                                .map(|&k| format!("'--{}'", opts[k].long))
                                .collect();
                            Err(format!(
                                "option '--{name}' is ambiguous; possibilities: {}",
                                all.join(" ")
                            ))
                        }
                    }
                }
            };
            items.push(match found {
                Err(e) => Item::Error(e),
                Ok(k) => {
                    let o = &opts[k];
                    match (o.has_arg, value) {
                        (false, None) => Item::Opt(k, None),
                        (false, Some(_)) => {
                            Item::Error(format!("option '--{}' doesn't allow an argument", o.long))
                        }
                        (true, Some(v)) => Item::Opt(k, Some(v)),
                        (true, None) if i < args.len() => {
                            i += 1;
                            Item::Opt(k, Some(args[i - 1].clone()))
                        }
                        (true, None) => {
                            Item::Error(format!("option '--{}' requires an argument", o.long))
                        }
                    }
                }
            });
            continue;
        }
        if arg.len() < 2 || !arg.starts_with('-') {
            operands.push(arg.clone());
            continue;
        }
        let chars: Vec<char> = arg[1..].chars().collect();
        let mut j = 0;
        while j < chars.len() {
            let c = chars[j];
            j += 1;
            let Some(k) = opts.iter().position(|o| o.short == Some(c)) else {
                items.push(Item::Error(format!("invalid option -- '{c}'")));
                continue;
            };
            if !opts[k].has_arg {
                items.push(Item::Opt(k, None));
                continue;
            }
            if j < chars.len() {
                items.push(Item::Opt(k, Some(chars[j..].iter().collect())));
            } else if i < args.len() {
                items.push(Item::Opt(k, Some(args[i].clone())));
                i += 1;
            } else {
                items.push(Item::Error(format!("option requires an argument -- '{c}'")));
            }
            break;
        }
    }
    (items, operands)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPTS: &[Opt] = &[
        Opt {
            long: "freq",
            short: Some('f'),
            has_arg: true,
        },
        Opt {
            long: "freq2",
            short: Some('F'),
            has_arg: true,
        },
        Opt {
            long: "format",
            short: Some('b'),
            has_arg: true,
        },
        Opt {
            long: "quiet",
            short: Some('q'),
            has_arg: false,
        },
        Opt {
            long: "state",
            short: None,
            has_arg: true,
        },
    ];

    fn run(args: &[&str]) -> (Vec<Item>, Vec<String>) {
        parse(
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            OPTS,
        )
    }

    fn opt(k: usize, v: &str) -> Item {
        Item::Opt(k, Some(v.to_string()))
    }

    #[test]
    fn options_and_operands_in_any_order() {
        let (items, operands) = run(&[
            "a",
            "--freq",
            "1",
            "b",
            "-q",
            "--freq2=2",
            "-f3",
            "-qf",
            "4",
        ]);
        assert_eq!(
            items,
            [
                opt(0, "1"),
                Item::Opt(3, None),
                opt(1, "2"),
                opt(0, "3"),
                Item::Opt(3, None),
                opt(0, "4")
            ]
        );
        assert_eq!(operands, ["a", "b"]);
    }

    #[test]
    fn prefixes_exact_names_and_double_dash() {
        let (items, operands) = run(&[
            "--fo", "g192", "--freq", "5", "--st", "new", "--", "-q", "-",
        ]);
        assert_eq!(items, [opt(2, "g192"), opt(0, "5"), opt(4, "new")]);
        assert_eq!(operands, ["-q", "-"]);
    }

    #[test]
    fn errors() {
        let (items, _) = run(&["--fr", "1", "--nope", "-x", "--quiet=1", "--state"]);
        let msgs: Vec<String> = items
            .into_iter()
            .map(|i| match i {
                Item::Error(e) => e,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            msgs,
            [
                "option '--fr' is ambiguous; possibilities: '--freq' '--freq2'",
                "unrecognized option '--nope'",
                "invalid option -- 'x'",
                "option '--quiet' doesn't allow an argument",
                "option '--state' requires an argument",
            ]
        );
    }
}
