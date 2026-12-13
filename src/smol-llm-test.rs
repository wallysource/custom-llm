use std::{collections::HashMap, hash::Hash};

struct Tokenizer
{
    vocabulary: HashMap<char,usize>,
    decodelib: HashMap<usize,char>
}
impl Tokenizer
{
    fn new()->Self
    {
        let mut vocabulary = HashMap::new();
        let mut decodelib = HashMap::new();
        vocabulary.insert('?',0);
        decodelib.insert(0,'?');
        Self {
            vocabulary,
            decodelib
        }
    }
    fn train(&mut self, text:&str)
    {
        for character in text.chars()
        {
            if !self.vocabulary.contains_key(&character)
            {
                let id = self.vocabulary.len();
                self.vocabulary.insert(character,id);
                self.decodelib.insert(id, character);
            }
        }
    }
    fn encode(&self, text:&String)->Vec<usize>
    {
        return text.chars().filter_map(|c| self.vocabulary.get(&c).copied()).collect()
    }
    fn decode(&self, arr:Vec<usize>)->String
    {
        arr.iter().filter_map(|n|self.decodelib.get(&n).copied()).collect()
    }
}