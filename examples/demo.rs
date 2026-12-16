use argparser::{
    ArgParser, ArgParserError, FlagSpec, OccurencePolicy, ParserConfig, ValuePolicy,
};


fn main() {
    let config: ParserConfig = ParserConfig::new(
        String::from("test"),
        vec![
            FlagSpec::new(
                String::from("lines"),
                Some(String::from("l")),
                Some(String::from("lines")),
                ValuePolicy::REQUIRED,
                OccurencePolicy::SINGLE,
            ),
            FlagSpec::new(
                String::from("number"),
                Some(String::from("n")),
                Some(String::from("number")),
                ValuePolicy::REQUIRED,
                OccurencePolicy::SINGLE,
            ),
            FlagSpec::new(
                String::from("val"),
                Some(String::from("v")),
                Some(String::from("val")),
                ValuePolicy::NONE,
                OccurencePolicy::COUNT,
            ),

        ],
        false,
    );
    let values: Vec<String> = vec![String::from("--lines=1"), String::from("-v"), String::from("test.txt")];
    let mut parser: ArgParser = ArgParser::new(&values, &config);
    match parser.parse() {
        Ok(_) => {
            println!("{:?}", parser.get_matches());
        }
        Err(e) => {
            println!("{}", e);
        }
    };
    //parser(&values, &config)
}
