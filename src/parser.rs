#[derive(Debug)]
pub struct TrieNode<T: 'static> {
    pub next: Option<phf::Map<u8, TrieNode<T>>>,
    pub value: Option<T>,
}

impl<T: 'static + core::fmt::Debug> TrieNode<T> {
    pub fn parse<'a>(&'static self, bytes: &'a [u8]) -> Option<(&'static T, &'a [u8])> {
        self.find_longest(bytes)
    }
    fn find_longest<'a>(&'static self, key: &'a [u8]) -> Option<(&'static T, &'a [u8])> {
        let Some(byte) = key.first() else {
            return self.value.as_ref().map(|value| (value, key));
        };
        let Some(next) = self.next.as_ref() else {
            return self.value.as_ref().map(|v| (v, key));
        };
        match next.get(byte) {
            Some(value) => {
                if let Some(r) = value.find_longest(&key[1..]) {
                    Some(r)
                } else {
                    self.value.as_ref().map(|v| (v, key))
                }
            }
            None => self.value.as_ref().map(|v| (v, key)),
        }
    }
}
pub struct Parser;
