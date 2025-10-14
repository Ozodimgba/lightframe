use wasmtime::{component::Component, Engine};
use std::path::PathBuf;

pub struct ComponentCache {
    cache_dir: PathBuf,
}

impl ComponentCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        std::fs::create_dir_all(&cache_dir).ok();
        Self { cache_dir }
    }
    
    // Serialize compiled component to disk
    pub fn store(&self, hash: u32, component: &Component) -> Result<(), CacheError> {
        let path = self.cache_dir.join(format!("{:x}.cwasm", hash));
        let bytes = component.serialize()?;
        std::fs::write(path, bytes)?;
        Ok(())
    }
    
    // Deserialize from disk (skip JIT compilation!)
    pub unsafe fn load(&self, hash: u32, engine: &Engine) -> Result<Component, CacheError> {
        let path = self.cache_dir.join(format!("{:x}.cwasm", hash));
        let bytes = std::fs::read(path)?;
        Component::deserialize(engine, &bytes)
    }
}