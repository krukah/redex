/// The widget a host element asks for with `data-redex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Widget {
    Rules,
    Examples,
    Workbench,
    Graph,
    Race,
}

impl std::str::FromStr for Widget {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "rules" => Ok(Self::Rules),
            "examples" => Ok(Self::Examples),
            "workbench" => Ok(Self::Workbench),
            "graph" => Ok(Self::Graph),
            "race" => Ok(Self::Race),
            _ => Err(()),
        }
    }
}
