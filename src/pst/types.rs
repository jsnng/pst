#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct DWord(pub [u8; 4]);

impl DWord {
    #[inline]
    pub const fn get(self) -> u32 {
        u32::from_le_bytes(self.0)
    }
    #[inline]
    pub const fn zero() -> Self {
        DWord([0u8; 4])
    }

    #[inline]
    pub const fn bytes(&self) -> &[u8; 4] {
        &self.0
    }
}

impl From<DWord> for u32 {
    #[inline]
    fn from(val: DWord) -> u32 { val.get() }
}

impl From<u32> for DWord { 
     #[inline]
    fn from(val: u32) -> DWord { DWord(val.to_le_bytes()) }
}

#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Word(pub [u8; 2]);

impl Word {
    #[inline]
    pub const fn get(self) -> u16 {
        u16::from_le_bytes(self.0)
    }
    #[inline]
    pub const fn zero() -> Self {
        Word([0u8; 2])
    }

    #[inline]
    pub const fn bytes(&self) -> &[u8; 2] {
        &self.0
    }
}

impl From<Word> for u16 {
    #[inline]
    fn from(val: Word) -> u16 { val.get() }
}

impl From<u16> for Word { 
     #[inline]
    fn from(val: u16) -> Word { Word(val.to_le_bytes()) }
}

#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct ULongLong(pub [u8; 8]);

impl ULongLong {
    #[inline]
    pub const fn get(self) -> u64 {
        u64::from_le_bytes(self.0)
    }
    #[inline]
    pub const fn zero() -> Self {
        ULongLong([0u8; 8])
    }

    #[inline]
    pub const fn bytes(&self) -> &[u8; 8] {
        &self.0
    }
}

impl From<ULongLong> for u64 {
    #[inline]
    fn from(val: ULongLong) -> u64 { val.get() }
}

impl From<u64> for ULongLong { 
     #[inline]
    fn from(val: u64) -> ULongLong { ULongLong(val.to_le_bytes()) }
}

#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Long(pub [u8; 4]);

impl Long {
    #[inline]
    pub const fn get(self) -> i32 {
        i32::from_le_bytes(self.0)
    }
    #[inline]
    pub const fn zero() -> Self {
        Long([0u8; 4])
    }

    #[inline]
    pub const fn bytes(&self) -> &[u8; 4] {
        &self.0
    }
    
}

impl From<Long> for i32 {
    #[inline]
    fn from(val: Long) -> i32 { val.get() }
}

impl From<i32> for Long { 
     #[inline]
    fn from(val: i32) -> Long { Long(val.to_le_bytes()) }
}
