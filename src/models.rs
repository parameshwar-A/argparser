use crate::errors::ArgParserError;
use std::collections::HashMap;
use std::slice::Iter;

#[derive(PartialEq)]
pub enum ValuePolicy {
    NONE,
    REQUIRED,
    OPTIONAL,
}

pub enum OccurencePolicy {
    SINGLE,
    OVERRIDE,
    COUNT,
    APPEND,
}

pub struct FlagSpec {
    id: String,
    shortname: Option<String>,
    longname: Option<String>,
    valuepolicy: ValuePolicy,
    occurencepolicy: OccurencePolicy,
}

pub struct ParserConfig {
    program: String,
    flagdef: Vec<FlagSpec>,
    interleave_flags: bool,
}

#[derive(Debug, Clone)]
pub struct FlagMatch {
    count: i32,
    value: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArgMatches {
    flags: HashMap<String, FlagMatch>,
    positionals: Vec<String>
}

pub struct ArgParser<'a> {
    args: Iter<'a, String>,
    config: &'a ParserConfig,
    matches: ArgMatches,
    raw_positional: bool,
}

impl ArgMatches {
    pub fn new(flags: HashMap<String, FlagMatch>) -> Self {
        Self { 
            flags: flags,
            positionals: Vec::new()
        }
    }

    pub fn get_mut_match(&mut self, flag: &str) -> Option<&mut FlagMatch> {
        self.flags.get_mut(flag)
    }
}

impl FlagSpec {
    pub fn new(
        fid: String,
        sn: Option<String>,
        ln: Option<String>,
        vp: ValuePolicy,
        op: OccurencePolicy,
    ) -> Self {
        Self {
            id: fid,
            shortname: sn,
            longname: ln,
            valuepolicy: vp,
            occurencepolicy: op,
        }
    }

    pub fn get_flagid(&self) -> &String {
        &self.id
    }

    pub fn get_shortname(&self) -> &Option<String> {
        &self.shortname
    }

    pub fn get_longname(&self) -> &Option<String> {
        &self.longname
    }

    pub fn get_valuepolicy(&self) -> &ValuePolicy {
        &self.valuepolicy
    }
}

impl ParserConfig {
    pub fn new(pg: String, fd: Vec<FlagSpec>, inf: bool) -> Self {
        Self {
            program: pg,
            flagdef: fd,
            interleave_flags: inf,
        }
    }

    pub fn get_flagdefs(&self) -> &Vec<FlagSpec> {
        &self.flagdef
    }

    pub fn get_flagdef(&self, name: &str, is_long: bool) -> Option<&FlagSpec> {
        for flag in &self.flagdef {
            if is_long {
                let value = match flag.get_longname() {
                    Some(value) => value,
                    None => continue,
                };
                if value == name {
                    return Some(&flag);
                }
            } else {
                let value = match flag.get_shortname() {
                    Some(value) => value,
                    None => continue,
                };
                if value == name {
                    return Some(&flag);
                }
            }
        }
        None
    }
}

impl<'a> ArgParser<'a> {
    pub fn new(args: &'a [String], config: &'a ParserConfig) -> Self {
        let result_map: HashMap<String, FlagMatch> = HashMap::new();
        Self {
            args: args.into_iter(),
            config: config,
            matches: ArgMatches::new(result_map),
            raw_positional: false,
        }
    }

    pub fn get_matches(&self) -> &ArgMatches {
        &self.matches
    }

    pub fn is_raw_positional(&self) -> &bool{
        &self.raw_positional
    }

    pub fn get_positionals(&self) -> &Vec<String>{
        &self.matches.positionals
    }

    fn parse_redirect_flag(&mut self) {}

    fn record_match(
        &mut self,
        flag: &FlagSpec,
        extracted_value: Option<String>,
    ) -> Result<(), ArgParserError> {
        match self.matches.get_mut_match(&flag.id) {
            Some(existing_value) => {
                match flag.occurencepolicy {
                    OccurencePolicy::SINGLE => {
                        return Err(ArgParserError::InvalidFlagError(format!(
                            "{} has value; Cannot Override",
                            &flag.id
                        )));
                    }
                    OccurencePolicy::OVERRIDE => {
                        existing_value.count += 1;
                        existing_value.value = extracted_value;
                    }
                    OccurencePolicy::COUNT => {
                        existing_value.count += 1;
                    }
                    OccurencePolicy::APPEND => (), //todo
                }
            }
            None => {
                self.matches.flags.insert(
                    flag.id.clone(),
                    FlagMatch {
                        count: 1,
                        value: extracted_value,
                    },
                );
            }
        }
        Ok(())
    }

    pub fn parse_long(&mut self, val: &str) -> Result<(), ArgParserError> {
        let longname = val.strip_prefix("--").ok_or_else(|| {
            ArgParserError::InvalidFlagError("Error Parsing one of the long flag".to_string())
        })?;
        let (normalized_name, attached_value) = match longname.split_once("=") {
            Some((name, v)) => (name, Some(v)),
            None => (longname, None),
        };
        let flag = self
            .config
            .get_flagdef(&normalized_name, true)
            .ok_or_else(|| {
                ArgParserError::InvalidFlagError("Invalid Flag for the command".to_string())
            })?;

        let extracted_value: Option<String> = match *flag.get_valuepolicy() {
            ValuePolicy::NONE => {
                if attached_value.is_some() {
                    return Err(ArgParserError::InvalidValueError(format!(
                        "--{} does not accept a value",
                        normalized_name
                    )));
                }
                None
            }
            ValuePolicy::OPTIONAL => attached_value.map(str::to_string),
            ValuePolicy::REQUIRED => match attached_value {
                Some(v) => Some(v.to_string()),
                None => {
                    let next_arg = self.args.next().ok_or_else(|| {
                        ArgParserError::InvalidValueError(format!(
                            "Missing value for --{}",
                            normalized_name
                        ))
                    })?;

                    if next_arg == "--" {
                        return Err(ArgParserError::InvalidValueError(format!(
                            "Missing value for --{} before --",
                            normalized_name
                        )));
                    }
                    Some(next_arg.clone())
                }
            },
        };

        self.record_match(&flag, extracted_value)?;
        Ok(())
    }

    fn parse_short(&mut self, val: &str) -> Result<(), ArgParserError> {
        let shortname = val.strip_prefix("-").ok_or_else(|| {
            ArgParserError::InvalidFlagError("Error parsing the short flag".to_string())
        })?;

        if shortname.is_empty(){
            return Err(ArgParserError::InvalidFlagError("Empty flag given only - is present".to_string()));
        }


        for (size, charc) in shortname.char_indices(){
            let flag = self
                .config
                .get_flagdef(&charc.to_string(), false) .ok_or_else(|| {
                    ArgParserError::InvalidFlagError("Invalid Flag for the command".to_string())
                })?;

           let chunk_size = charc.len_utf8();
            let next_chunk = &shortname[chunk_size+size..];
            match flag.get_valuepolicy(){
                ValuePolicy::NONE => {
                    self.record_match(&flag, None)?;
                },
                ValuePolicy::REQUIRED => {
                    if next_chunk.len() > 0{
                        self.record_match(&flag, Some(next_chunk.to_string()))?;
                        return Ok(());
                    }
                    else{
                        let next_arg = self.args.next().ok_or_else(|| {
                            ArgParserError::InvalidValueError(format!(
                                "Missing value for -{}",
                                &charc 
                            ))
                        })?;
    
                        if next_arg == "--" {
                            return Err(ArgParserError::InvalidValueError(format!(
                                "Missing value for -{} before --",
                                &charc
                            )));
                        }
                        self.record_match(&flag, Some(next_arg.clone()))?;
                        return Ok(());
                    }
                },
                ValuePolicy::OPTIONAL => {
                    if next_chunk.len() > 0{
                        self.record_match(&flag, Some(next_chunk.to_string()))?;
                        return Ok(());
                    }
                    else{
                        self.record_match(&flag, None)?;
                    }
                }
            }
        }
        Ok(())
    }

    // Add Custom Error and then trace it back to main
    //
    pub fn parse(&mut self) -> Result<(), ArgParserError> {
        while let Some(arg) = self.args.next() {
            if *self.is_raw_positional(){
                self.matches.positionals.push(arg.to_string());
                continue;
            }
            match arg.as_str() {
                "-" => {
                    self.matches.positionals.push("-".to_string());
                },
                "--" => {
                    self.raw_positional = true;
                    continue;
                },
                val if val.starts_with("--") => self.parse_long(val)?,
                val if val.starts_with("-") => self.parse_short(val)?,
                &_ => {
                    self.matches.positionals.push(arg.to_string());
                },
            }
        }
        Ok(())
    }
}
