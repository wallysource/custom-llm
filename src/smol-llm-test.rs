use std::{collections::HashMap, hash::Hash};
use std::io;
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
    fn decode(&self, arr:&Vec<usize>)->String
    {
        arr.iter().filter_map(|n|self.decodelib.get(&n).copied()).collect()
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f32>,
}

impl Matrix {
    /// Creates a new `rows x cols` matrix initialized to `0.0`.
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    /// Sets the value at `(row, col)` (0-indexed).
    /// Panics if `row` or `col` is out of bounds.
    pub fn set(&mut self, row: usize, col: usize, value: f32) {
        assert!(
            row < self.rows && col < self.cols,
            "index ({row}, {col}) out of bounds for {}x{} matrix",
            self.rows,
            self.cols
        );
        self.data[row * self.cols + col] = value;
    }

    /// Gets the value at `(row, col)` (0-indexed).
    /// Panics if `row` or `col` is out of bounds.
    pub fn get(&self, row: usize, col: usize) -> f32 {
        assert!(
            row < self.rows && col < self.cols,
            "index ({row}, {col}) out of bounds for {}x{} matrix",
            self.rows,
            self.cols
        );
        self.data[row * self.cols + col]
    }
    pub fn add_toself(&self,b:&Matrix)
    {
        for i in b.rows
        {
            for j in b.cols
            {
                self.set(i,j,b.get(i,j)+self.get(i,j));
            }
        }
    }
    pub fn add(&self,b:&Matrix)->Matrix
    {
        for i in b.rows
        {
            for j in b.cols
            {
                self.set(i,j,b.get(i,j)+self.get(i,j));
            }
        }
    }
    pub fn transpose_self(&self)
    {
        let temp = Matrix::new(self.rows,self.cols);
        for i in self.rows
        {
            for j in self.cols
            {
                temp.set(i,j,self.get(i,j));
            }
        }
        for i in self.rows
        {
            for j in self.cols
            {
                self.set(i,j,temp.get(j,i));
            }
        }
    }
    pub fn transpose(&self)->Matrix
    {
        let temp = Matrix::new(self.rows,self.cols);
        for i in self.rows
        {
            for j in self.cols
            {
                temp.set(i,j,self.get(i,j));
            }
        }
        for i in self.rows
        {
            for j in self.cols
            {
                temp.set(i,j,self.get(j, i));
            }
        }
        return temp;
    }
    pub fn multiply_self(&self,w:&Matrix)
    {

    }
    pub fn multiply(&self,w:&Matrix)->Matrix
    {

    }
}
pub struct Neuron{
    pub weights:Matrix,
    pub bias:Matrix,
    pub inputsize:usize,
    pub outputsize:usize,
}
impl Neuron{
    pub fn new(weight:Matrix,bias:Matrix) ->Self
    {
        //if input is column matrix of size 3 (neuron takes 3 inputs, returns 4 outputs) then weights will be 3 wide and 4 tall
        Self { weights: weight, bias: bias, inputsize: weight.rows, outputsize: weight.cols }
    }
    pub fn compute_result(&self,a:Matrix)->Matrix
    {
        return a.multiply(&self.weights).add(&self.bias);
    }
}
fn main()
{
    println!("enter a string");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("no");
    input = input.trim_end().to_string();
    let mut tokenizer = Tokenizer::new();
    tokenizer.train(&input);
    println!("encoding input: {:?}",tokenizer.encode(&input));
    let ve:Vec<usize> = tokenizer.encode(&input);
    println!("decoding it back: {:?}",tokenizer.decode(&ve));
    input = String::new();
    println!("press ENTER to continue");
    io::stdin().read_line(&mut input).expect("no");
}