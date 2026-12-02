#[derive(Default, Debug)]
pub struct MetadataChanges {
    entries: Vec<(String, String)>,
}

impl MetadataChanges {
    pub fn set(mut self, tag: String, value: String) -> Self {
        self.entries.push((tag, value));
        self
    }

    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    pub fn merge(mut self, mut other_changes: MetadataChanges) -> Self {
        self.entries.append(&mut other_changes.entries);
        self
    }
}
