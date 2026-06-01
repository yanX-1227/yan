use crate::common::*;

pub const PAGE_SIZE: usize = 8192;
pub const PAGE_HEADER_SIZE: usize = 4 + 1 + 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PageType {
    Data,
    Index,
    FreeSpace,
}

pub struct Page {
    id: PageId,
    page_type: PageType,
    data: [u8; PAGE_SIZE],
    free_space_offset: u16,
}

impl Page {
    pub fn new(id: PageId, page_type: PageType) -> Self {
        let mut data = [0u8; PAGE_SIZE];
        data[0..4].copy_from_slice(&id.0.to_be_bytes());
        data[4] = match page_type {
            PageType::Data => 0,
            PageType::Index => 1,
            PageType::FreeSpace => 2,
        };
        let free_space_offset = PAGE_HEADER_SIZE as u16;
        data[5..7].copy_from_slice(&free_space_offset.to_be_bytes());

        Page {
            id,
            page_type,
            data,
            free_space_offset,
        }
    }

    pub fn from_bytes(id: PageId, bytes: [u8; PAGE_SIZE]) -> Self {
        let page_type = match bytes[4] {
            0 => PageType::Data,
            1 => PageType::Index,
            2 => PageType::FreeSpace,
            _ => PageType::Data,
        };

        let free_space_offset = u16::from_be_bytes([bytes[5], bytes[6]]);

        Page {
            id,
            page_type,
            data: bytes,
            free_space_offset,
        }
    }

    pub fn id(&self) -> PageId {
        self.id
    }

    pub fn page_type(&self) -> PageType {
        self.page_type
    }

    pub fn to_bytes(&self) -> &[u8; PAGE_SIZE] {
        &self.data
    }

    pub fn free_space(&self) -> usize {
        PAGE_SIZE - self.free_space_offset as usize
    }

    pub fn read(&self, offset: usize, length: usize) -> Result<&[u8]> {
        if offset + length > PAGE_SIZE {
            return Err(SqlError::StorageError("Read beyond page boundary".to_string()));
        }
        Ok(&self.data[offset..offset + length])
    }

    pub fn write(&mut self, offset: usize, data: &[u8]) -> Result<()> {
        if offset + data.len() > PAGE_SIZE {
            return Err(SqlError::StorageError("Write beyond page boundary".to_string()));
        }
        self.data[offset..offset + data.len()].copy_from_slice(data);
        Ok(())
    }

    pub fn append(&mut self, data: &[u8]) -> Result<usize> {
        if self.free_space() < data.len() {
            return Err(SqlError::StorageError("Not enough free space in page".to_string()));
        }

        let offset = self.free_space_offset as usize;
        self.data[offset..offset + data.len()].copy_from_slice(data);
        self.free_space_offset += data.len() as u16;

        self.data[5..7].copy_from_slice(&self.free_space_offset.to_be_bytes());

        Ok(offset)
    }
}

impl Clone for Page {
    fn clone(&self) -> Self {
        Page {
            id: self.id,
            page_type: self.page_type,
            data: self.data,
            free_space_offset: self.free_space_offset,
        }
    }
}
