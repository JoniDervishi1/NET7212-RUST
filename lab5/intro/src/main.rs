use std::fmt;
use std::fmt::Error;
use std::fmt::Formatter;
use std::str::FromStr;
use crate::List::Cons;
use crate::List::Nil;

#[derive(Debug, Clone, PartialEq)]
pub enum List<T> {
    Nil,
    Cons(T, Box<List<T>>), //cons consisting of a head 132 and the tail being list
}

pub struct ListIter<T>{
    list:List<T>
}

impl Iterator for ListIter<T>{
    type Item = List<T>;

    fn next(&mut self) -> Option<Self::Item>{
        let current = std::mem::replace(&mut self.list, List::Nil); //take ownership of list first

        match current{

            List::Nil => None,
            List::Cons(val, next) => {
                self.list = *next;
                Some(val)
            }
        }
    }
}

impl List{
    fn iter(self) -> ListIter{
        ListIter{list: self}
    }
}

impl<T: fmt::Display> fmt::Display for List<T>{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error>{
        match self{
            List::Nil => write!(f, "Nil"),
            List::Cons(val, list) =>{
                write!(f, "[{} {}]", val, list) //this is going to recursively do it, no need to be like write!(f) + fmt(rest)
            }
        }
    }
}

impl<T> From<Vec<T>> for List<T>{
    fn from(value: Vec<T>) -> Self{
        match value.as_slice(){
            [] => List::Nil,
            [e] => List::Cons(*e, Box::new(List::Nil)),
            [head, tail @ ..] => List::Cons(*head, Box::new(List::from(tail.to_vec()))),
        }
    }
}



impl<T> From<List<T>> for Vec<T>{
    fn from(list: List<T>) -> Self{
        match list{
            List::Nil => Vec::new(),
            List::Cons(head,tail) => {
                let mut vec = Vec::new();
                vec.push(head);
                vec.extend(Vec::<T>::from(*tail)); //extend add all elements
                vec
            }
        }
    }
}

/*
The compiler is trying to give it a size, but list contains list so infinite, 
Recursively calling iteself, not pointer so goes to infty 
using a pointer to store the data on the heap like Box would stop it from recusing to infty
 */
#[derive(Debug)]
struct Stack{
    size:i32,
    list:List,
}

impl Stack{
    fn new() -> Self{ Stack{size:0, list:List::Nil} } 

    fn push(&mut self, value: i32){
        self.size += 1;

        let old_list = std::mem::replace(&mut self.list, List::Nil);
        self.list = List::Cons(value, Box::new(old_list));
    }

    fn pop(&mut self) -> Option<i32>{
        let list = std::mem::replace(&mut self.list, List::Nil); //replacing the list with nil

        match list {
            List::Nil => None,
            List::Cons(value, next) => {
                self.list = *next;
                self.size -= 1;
                Some(value)
            }
        }
    }
}

impl fmt::Display for Stack{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error>{
        write!(f, "Size {}, List {}", self.size, self.list)
    }
}

impl From<Vec<i32>> for Stack{
    fn from(vec:Vec<i32>) -> Self{
        let size = i32::try_from(vec.len()).expect("usize too large for i32");
        let list = List::from(vec);

        Stack { size, list }
    }
}

impl From<Stack> for Vec<i32>{
    fn from(stack:Stack) -> Self{
        Vec::from(stack.list)
    }
}

impl FromStr for Stack {
    type Err = String;

    // Required method
    fn from_str(s: &str) -> Result<Self, Self::Err>{
        let values: Vec<i32> = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or("stack must be wrapped in [ ]".to_string())?
            .split(',')
            .map(|value| {
                value
                    .trim()
                    .parse::<i32>()
                    .map_err(|e| format!("invalid number '{}': {}", value.trim(), e))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Stack::from(values))
    }
}

impl IntoIterator for List {
    type Item = i32;
    type IntoIter = ListIter;

    fn into_iter(self) -> Self::IntoIter {
        ListIter { list: self }
    }
}

fn main() {
    println!("Hello, world!");
    let _empty: List = List::Nil; //construction an empty list
    let _one_el: List = List::Cons(8,Box::new(List::Nil));
    let _two_el: List = List::Cons(5, Box::new(List::Cons(3, Box::new(List::Nil))));
    let _list: List = List::Cons(12 , Box::new(List::Cons(99, Box::new(List::Cons(37, Box::new(List::Nil))))));

    let mut s = Stack::new();
    s.push(10);
    s.push(20);
    s.push(30);

    println!("stack content: {s}");
    println!("list = {_list:#?}");

    // Vec<i32> -> List
    let v = vec![1, 2, 3];
    assert_eq!(
        List::from(v),
        crate::List::Cons(1, Box::new(crate::List::Cons(2, Box::new(crate::List::Cons(3, Box::new(crate::List::Nil))))))
    );

    // List -> Vec<i32>
    let l = crate::List::Cons(1, Box::new(crate::List::Cons(2, Box::new(crate::List::Cons(3, Box::new(crate::List::Nil))))));
    assert_eq!(
        vec![1, 2, 3],
        Vec::<i32>::from(l)
    );

    let l = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    let mut i = l.iter();
    assert_eq!(i.next(), Some(1));
    assert_eq!(i.next(), Some(2));
    assert_eq!(i.next(), Some(3));
    assert_eq!(i.next(), None);

    let l = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    for e in l {
        println!("list element: {e}");
    }
}
