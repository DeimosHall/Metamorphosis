#[derive(Default, Debug)]
pub struct MetadataChanges {
    entries: Vec<(String, String)>,
}

impl MetadataChanges {
    /// Apends a (tag, value) pair to the MetadataChanges
    ///
    /// Duplicates are possible, so the caller must take care of them
    pub fn set(mut self, tag: String, value: String) -> Self {
        self.entries.push((tag, value));
        self
    }

    /// Returns the inner (tag, value) vector
    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    /// Merges the `other_changes` into the inner `changes` of the caller
    pub fn merge(mut self, mut other_changes: MetadataChanges) -> Self {
        self.entries.append(&mut other_changes.entries);
        self
    }
}
