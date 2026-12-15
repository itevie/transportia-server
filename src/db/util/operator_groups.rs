use std::sync::LazyLock;

pub struct OperatorGroup {
    /// Name only like "Bee Network"
    /// In DB for codes it will be TRANSPORTIA_GROUP_{name}
    /// For visible name it will be Group: {name}
    pub name: String,
    pub short: String,
    pub operator_codes: Vec<String>
}

pub static OPERATOR_GROUPS: LazyLock<Vec<OperatorGroup>> = LazyLock::new(|| {
    vec![
        OperatorGroup {
            name: "Bee Network".to_string(),
            short: "BN".to_string(),
            operator_codes: vec![
                "BNSM".to_string(),
                "BNFM".to_string(),
                "BNML".to_string(),
                "BNDB".to_string(),
                "BNVB".to_string(),
                "BNGN".to_string()
            ],
        },
        OperatorGroup {
            name: "Stagecoach".to_string(),
            short: "SC".to_string(),
            operator_codes: [
                "SCNE",
                "SCSO",
                "SCEK",
                "SCEM",
                "SCCM",
                "SCEM",
                "SCNH",
                "SCMY",
                "SCSO",
                "SCNE",
                "SCGL",
                "SCCU",
                "SCCM",
                "SYRK",
                "SCMY",
                "SDVN",
                "SSWL",
                "SCOX",
                "SCNH",
                "BNSM"
            ].iter().map(|x| x.to_string()).collect(),
        },
        OperatorGroup {
            name: "Arriva".to_string(),
            short: "AV".to_string(),
            operator_codes: [
                "ARBB",
                "ACYM",
                "ANEA",
                "ADER",
                "AMID",
                "AMTM",
                "AKSS",
                "ALNO",
                "ALSO",
                "AMSY",
                "ANUM",
                "ANWE",
                "ARHE",
                "AMNO",
                "WRAY"
            ].iter().map(|x| x.to_string()).collect(),
        },
        OperatorGroup {
            name: "First".to_string(),
            short: "FT".to_string(),
            operator_codes: [
                "FABD",
                "RRAR",
                "FTVA",
                "FBRA",
                "CC",
                "FCYM",
                "FBOS",
                "FECS",
                "FESX",
                "FHUD",
                "FDOR",
                "FHAM",
                "FALM",
                "FLDS",
                "FLEI",
                "FPOT",
                "FSYO",
                "FBRI",
                "FHAL",
                "FSMR",
                "FYOR",
                "BNFM"
            ].iter().map(|x| x.to_string()).collect(),
        }
    ]
});

pub fn make_operator_group_name(code: String) -> String {
    format!("Group: {code}")
}

pub fn make_operator_group_code(code: String) -> String {
    format!("TGROUP{code}")
}

pub fn check_operator_group(code: Option<String>) -> Option<Vec<String>> {
    let code = code?;

    match OPERATOR_GROUPS
        .iter()
        .find(|group| make_operator_group_code(group.short.clone()) == code)
        .map(|group| group.operator_codes.clone()) {
        None => Some(vec![code]),
        Some(v) => Some(v)
    }
}