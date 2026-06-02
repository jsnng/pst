
#[repr(u8)]
pub enum NodeType {
    HID = 0x00,
    Internal = 0x01,
    NormalFolder = 0x02,
    SearchFolder = 0x03,
    NormalMessage = 0x04,
    Attachment = 0x05,
    SearchUpdateQueue = 0x06,
    SearchCriteiaObject = 0x07,
    AssocMessage = 0x08,
    ContentsTableIndex = 0x0a,
    ReceiveFolderTable = 0x0b,
    OutgoingQueueTable = 0x0c,
    HierarchyTable  = 0x0d,
    ContentsTable = 0x0e,
    AssocContentsTable = 0x0f,
    SearchContentsTable = 0x10,
    AttachmentTable = 0x11,
    RecipientTable = 0x12,
    SearchTableInde = 0x013,
    LTP = 0x1f,

}

pub struct NID(u32);
pub enum BID {

}
