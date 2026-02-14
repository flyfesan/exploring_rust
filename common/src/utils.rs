use std::fmt;

pub struct PrintableVec(Vec<u8>);

impl PrintableVec {
    pub fn extend(&mut self, slice: Vec<u8>) {
        self.0.extend(slice);
    }

    pub fn inner(&self) -> Vec<u8> {
        self.0.clone()
    }
}

impl fmt::Display for PrintableVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        self.0
            .iter()
            .for_each(|value| write!(f, " {} ", value).expect("couldn't display vect values"));
        write!(f, "]")?;

        Ok(())
    }
}
