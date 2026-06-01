use crate::common::*;
use crate::storage::page::*;
use std::collections::{HashMap, LinkedList};

pub struct BufferPool {
    capacity: usize,
    pages: HashMap<PageId, Page>,
    lru: LinkedList<PageId>,
    dirty: HashMap<PageId, bool>,
}

impl BufferPool {
    pub fn new(capacity: usize) -> Self {
        BufferPool {
            capacity,
            pages: HashMap::new(),
            lru: LinkedList::new(),
            dirty: HashMap::new(),
        }
    }

    pub fn get_page(&mut self, page_id: PageId) -> Result<&Page> {
        if let Some(page) = self.pages.get(&page_id) {
            let mut new_lru = LinkedList::new();
            for &id in self.lru.iter() {
                if id != page_id {
                    new_lru.push_back(id);
                }
            }
            new_lru.push_front(page_id);
            self.lru = new_lru;
            Ok(page)
        } else {
            Err(SqlError::StorageError("Page not found in buffer pool".to_string()))
        }
    }

    pub fn get_page_mut(&mut self, page_id: PageId) -> Result<&mut Page> {
        if let Some(page) = self.pages.get_mut(&page_id) {
            let mut new_lru = LinkedList::new();
            for &id in self.lru.iter() {
                if id != page_id {
                    new_lru.push_back(id);
                }
            }
            new_lru.push_front(page_id);
            self.lru = new_lru;
            Ok(page)
        } else {
            Err(SqlError::StorageError("Page not found in buffer pool".to_string()))
        }
    }

    pub fn put_page(&mut self, page_id: PageId, page: Page) -> Result<()> {
        if self.pages.len() >= self.capacity && !self.pages.contains_key(&page_id) {
            self.evict()?;
        }

        let mut new_lru = LinkedList::new();
        for &id in self.lru.iter() {
            if id != page_id {
                new_lru.push_back(id);
            }
        }
        new_lru.push_front(page_id);
        self.lru = new_lru;

        self.pages.insert(page_id, page);
        self.dirty.insert(page_id, false);

        Ok(())
    }

    pub fn mark_dirty(&mut self, page_id: PageId) -> Result<()> {
        if self.pages.contains_key(&page_id) {
            self.dirty.insert(page_id, true);
            Ok(())
        } else {
            Err(SqlError::StorageError("Page not found in buffer pool".to_string()))
        }
    }

    fn evict(&mut self) -> Result<()> {
        if let Some(&page_id) = self.lru.back() {
            if let Some(&is_dirty) = self.dirty.get(&page_id) {
                if is_dirty {
                    println!("Flushing dirty page: {:?}", page_id);
                }
            }
            self.pages.remove(&page_id);
            self.dirty.remove(&page_id);
            self.lru.pop_back();
        }
        Ok(())
    }

    pub fn flush_all(&mut self) -> Result<()> {
        for (&page_id, &is_dirty) in &self.dirty {
            if is_dirty {
                println!("Flushing page: {:?}", page_id);
            }
        }
        self.dirty.clear();
        Ok(())
    }

    pub fn contains(&self, page_id: PageId) -> bool {
        self.pages.contains_key(&page_id)
    }

    pub fn size(&self) -> usize {
        self.pages.len()
    }
}
