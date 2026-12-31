use crate::Support::Json::JsonValue;

#[derive(Clone)]
pub struct LanguageProfile {
    pub Name: String,
    pub Layers: Vec<JsonValue>,
}

impl LanguageProfile {
    fn Find(&self, Key: &str) -> Option<&JsonValue> {
        self.Layers.iter().rev().find_map(|Layer| Layer.Get(Key))
    }

    pub fn Flag(&self, Key: &str) -> bool {
        self.Find(Key).and_then(JsonValue::AsBoolean).unwrap_or(false)
    }

    pub fn Number(&self, Key: &str) -> usize {
        self.Find(Key).and_then(JsonValue::AsNumber).map_or(0, |Value| Value.max(0.0) as usize)
    }

    pub fn Text(&self, Key: &str) -> String {
        self.Find(Key).and_then(JsonValue::AsText).unwrap_or_default().to_string()
    }

    pub fn List(&self, Key: &str) -> Vec<String> {
        let Values = match self.Find(Key) {
            Some(Value) => Value.AsList(),
            None => return Vec::new(),
        };
        Values.iter().filter_map(JsonValue::AsText).filter(|Value| !Value.is_empty()).map(str::to_string).collect()
    }

    pub fn Pairs(&self, Key: &str) -> Vec<(String, String)> {
        let Values = match self.Find(Key) {
            Some(Value) => Value.AsList(),
            None => return Vec::new(),
        };
        Values
            .iter()
            .filter_map(|Value| match Value.AsList() {
                [Open, Close] => Some((Open.AsText()?.to_string(), Close.AsText()?.to_string())),
                _ => None,
            })
            .filter(|(Open, Close)| !Open.is_empty() && !Close.is_empty())
            .collect()
    }

    pub fn Mapping(&self, Key: &str) -> Vec<(String, String)> {
        let Entries = match self.Find(Key) {
            Some(Value) => Value.Entries(),
            None => return Vec::new(),
        };
        Entries.iter().filter_map(|(Name, Value)| Some((Name.clone(), Value.AsText()?.to_string()))).collect()
    }

    pub fn Effective(&self) -> Vec<(String, String)> {
        let mut Keys: Vec<&str> = Vec::new();
        for Layer in &self.Layers {
            for (Name, _) in Layer.Entries() {
                if Name != "Languages" && !Keys.contains(&Name.as_str()) {
                    Keys.push(Name);
                }
            }
        }
        Keys.into_iter().filter_map(|Key| Some((Key.to_string(), self.Find(Key)?.Describe()))).collect()
    }
}
