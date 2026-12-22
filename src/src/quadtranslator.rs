use std::ffi::{c_char, CStr};
use oxrdf::{BlankNode, NamedOrBlankNode, Term, Literal, NamedNode};
use oxrdf::{Quad, GraphName};
use std::collections::HashMap;

pub struct QuadTranslator {
    bnodemap: HashMap<String, BlankNode>,
}

impl QuadTranslator {
    pub fn new() -> Self {
        Self {
            bnodemap: HashMap::new(),
        }
    }

    fn get_bnode(&mut self, key: &str) -> BlankNode {
        let m = &mut self.bnodemap;
        match m.get(key){
            Some(bnode) => bnode.clone(),
            None => {
                let bnode = BlankNode::default();
                m.insert(key.to_owned(), bnode.clone());
                bnode
            },
        }
    }

    pub fn ctriple_to_quad(
        &mut self,
        subject: *const c_char, subject_type: u8,
        predicate: *const c_char,
        object: *const c_char, object_suffix: *const c_char,
        object_type: u8,
    ) -> Result<Quad, ()>
    {
        let subj = match self.generate_IdentifiedNode(subject, subject_type)
        {
            Ok(x) => x,
            Err(_) => {
                eprintln!("Failed to translate subject");
                return Err(());
            },
        };
        let pred = match generate_IRI(predicate) {
            Ok(x) => x,
            Err(_) => {
                eprintln!("Failed to translate predicate");
                return Err(());
            },
        };
        let obj = match self.generate_Term(object, object_suffix, object_type)
        {
            Ok(x) => x,
            Err(_) => {
                eprintln!("Failed to translate object with:");
                return Err(());
            },
        };
        Ok(Quad::new(subj, pred, obj, GraphName::DefaultGraph))
    }


    fn get_bnode_from_cchar(&mut self, key: *const c_char) -> Result<BlankNode, ()> {
        if key.is_null(){
            return Err(());
        }
        let x = match unsafe{ CStr::from_ptr(key) }.to_str() {
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        Ok(self.get_bnode(x))
    }


    fn generate_IdentifiedNode(
        &mut self,
        value: *const c_char, value_type: u8,
        ) -> Result<NamedOrBlankNode, ()>
    {
        match value_type {
            0 => match generate_IRI(value) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            1 => match self.get_bnode_from_cchar(value) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            _ => Err(())
        }
    }

    fn generate_Term(
        &mut self,
        value: *const c_char, value_suffix: *const c_char,
        value_type: u8,
        ) -> Result<Term, ()>
    {
        match value_type {
            0 => match generate_IRI(value) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            1 => match self.get_bnode_from_cchar(value) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            2 => match generate_typed_literal(value, value_suffix) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            3 => match generate_lang_literal(value, value_suffix) {
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            },
            _ => Err(())
        }
    }

}

fn generate_lang_literal(
    value: *const c_char, value_suffix: *const c_char,
) -> Result<Literal, ()> {
    if value.is_null(){
        return Err(());
    }
    let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
        Ok(x) => x,
        Err(_) => {return Err(());},
    };
    if value_suffix.is_null(){
        Ok(Literal::new_language_tagged_literal_unchecked(obj, "").into())
    } else {
        let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
        let suf = match suf_c.to_str() {
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        Ok(Literal::new_language_tagged_literal_unchecked(obj, suf).into())
    }
}


fn transform_n3_to_ox(value: *const c_char) -> Result<Vec<u8>, ()> {
    use std::cmp::min;
    let mut qq: Vec<u8> = Vec::new();
    let val_bytes: &[u8] = match unsafe{ CStr::from_ptr(value) }.to_str() {
        Ok(x) => x.as_bytes(),
        Err(_) => {return Err(());},
    };
    let mut i: usize = 0;
    while let Some(x) = val_bytes.get(i..min(i+2, val_bytes.len())) {
        match x {
            //TODO missing \UXXXXXXXX
            [b'\\', b'u'] => {
                let symbol = match val_bytes.get(i+2..i+6) {
                    Some([a, b, c, d]) => {
                        transform_unicode_to_utf8([*a, *b, *c, *d])
                    },
                    Some(_) | None => {
                        return Err(());
                    },
                };
                match symbol {
                    Ok(sym) => {qq.extend(sym.as_bytes());},
                    Err(_e) => {return Err(());},
                }
                i+=5;
            },
            [b'\\', b'\\'] => {
                i+=1; qq.push(b'\\');
            },
            [b'\\', b'n'] => {
                i+=1; qq.push(b'\n');
            },
            [b'\\', b't'] => {
                i+=1; qq.push(b'\t');
            },
            [b'\\', b'\''] => {
                i+=1; qq.push(b'\'');
            },
            [b'\\', b'\"'] => {
                i+=1; qq.push(b'\"');
            },
            [a, _] | [a] => {
                qq.push(*a);
            },
            _ => {break;},
        }
        i += 1;
    }
    Ok(qq)
}


fn transform_unicode_to_utf8(value: [u8; 4]) -> Result<String, ()> {
    let value_str = match str::from_utf8(&value){
        Ok(x) => x,
        Err(_e) => {return Err(());},
    };
    let value_int = match u16::from_str_radix(value_str, 16){
        Ok(x) => x,
        Err(_e) => {return Err(());},
    };
    Ok(String::from_utf16_lossy(&[value_int]))
}


fn generate_typed_literal(
    value: *const c_char, value_suffix: *const c_char,
) -> Result<Literal, ()> {
    if value.is_null(){
        return Err(());
    }
    let qq = match transform_n3_to_ox(value){
        Ok(x) => x,
        Err(e) => {return Err(e);},
    };
    let qq2 = match str::from_utf8(qq.as_slice()){
        Ok(x) => x,
        Err(e) => {return Err(());},
    };
    //let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
    //    Ok(x) => x,
    //    Err(_) => {return Err(());},
    //};
    if value_suffix.is_null(){
        Ok(Literal::new_simple_literal(qq2).into())
    } else {
        let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
        let suf_iri = match suf_c.to_str() {
            Ok(suf) => match NamedNode::new(suf) {
                Ok(x) => x,
                Err(_) => {return Err(());},
            },
            Err(_) => {return Err(());},
        };
        Ok(Literal::new_typed_literal(qq2, suf_iri).into())
    }
}

fn generate_IRI(value: *const c_char) -> Result<NamedNode, ()>
{
    if value.is_null() {
        return Err(());
    }
    let x: &str = match unsafe {CStr::from_ptr(value)}.to_str(){
        Ok(x) => x,
        Err(_) => {return Err(());},
    };
    match NamedNode::new(x) {
        Ok(x) => Ok(x),
        Err(_) => Err(()),
    }
}
