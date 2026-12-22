pub trait Entropy {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), std::io::Error>;
}
