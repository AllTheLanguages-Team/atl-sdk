// atl::wire: the binary encoding of typed network messages and saved state.
// Copyright (c) 2026 The ATL Team.

use alloc::string::String;
use alloc::vec::Vec;

use crate::sys;
use crate::value::{Global, Type, Value};

/// Hashes text with the FNV-1a hash. Used for the type and layout hashes at the start of each
/// message.
///
/// # Arguments
/// * `s` - the text to hash.
///
/// # Returns
/// The hash.
pub const fn fnv(s: &str) -> u32 {
    fnv_from(s, 2166136261)
}

/// Continues an FNV-1a hash with more text, to build one hash from several parts.
///
/// # Arguments
/// * `s` - the text to add.
/// * `h` - the hash so far.
///
/// # Returns
/// The combined hash.
pub const fn fnv_from(s: &str, mut h: u32) -> u32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        h = (h ^ b[i] as u32).wrapping_mul(16777619);
        i += 1;
    }
    h
}

/// Combines a hash with another value, to build one hash from several parts.
///
/// # Arguments
/// * `h` - the hash so far.
/// * `v` - the value to add.
///
/// # Returns
/// The combined hash.
pub const fn mix(h: u32, v: u32) -> u32 {
    (h ^ v).wrapping_mul(16777619).wrapping_add(0x9e3779b9)
}

/// The compiler's name for a type, as used in log messages, for example "lamp::State".
///
/// # Returns
/// The type's name.
pub fn type_name<T: ?Sized>() -> &'static str {
    core::any::type_name::<T>()
}

/// Builds a message's bytes. Game objects in the message are stored separately and written as an
/// index.
#[derive(Default)]
pub struct Writer {
    buf: Vec<u8>,
    objects: Vec<Value>,
}

impl Writer {
    /// Starts an empty message.
    ///
    /// # Returns
    /// The writer.
    pub fn new() -> Writer {
        Writer::default()
    }

    /// Appends raw bytes.
    ///
    /// # Arguments
    /// * `b` - the bytes to append.
    pub fn bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }

    /// Appends one byte.
    ///
    /// # Arguments
    /// * `v` - the byte.
    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// Appends a 32-bit number as 4 bytes.
    ///
    /// # Arguments
    /// * `v` - the number.
    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    /// Appends a number in a variable-length form: small numbers take fewer bytes.
    ///
    /// # Arguments
    /// * `v` - the number.
    pub fn varint(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.u8(v as u8 | 0x80);
            v >>= 7;
        }
        self.u8(v as u8);
    }

    /// Stores a game object (a Shape, Player, ...) next to the bytes, so the game can send it as an
    /// object.
    ///
    /// # Arguments
    /// * `v` - the game object to store, such as a Shape or Player.
    ///
    /// # Returns
    /// Its index, which the caller writes into the bytes in its place.
    pub fn object(&mut self, v: Value) -> usize {
        self.objects.push(v);
        self.objects.len() - 1
    }

    /// The bytes written so far.
    ///
    /// # Returns
    /// The bytes.
    pub fn buffer(&self) -> &[u8] {
        &self.buf
    }

    /// The game objects stored so far, in index order.
    ///
    /// # Returns
    /// The objects.
    pub fn objects(&self) -> &[Value] {
        &self.objects
    }
}

/// Reads a message's bytes. A read past the end or of invalid data marks the reader as failed
/// instead of stopping the mod; failed reads give zeros. Check ok() or done() when finished.
pub struct Reader<'a> {
    bytes: &'a [u8],
    objects: Value,
    pos: usize,
    ok: bool,
}

impl<'a> Reader<'a> {
    /// Starts reading a message.
    ///
    /// # Arguments
    /// * `bytes` - the message's bytes.
    /// * `objects` - the payload table holding the game objects the message refers to.
    ///
    /// # Returns
    /// The reader.
    pub fn new(bytes: &'a [u8], objects: Value) -> Reader<'a> {
        Reader { bytes, objects, pos: 0, ok: true }
    }

    /// Reads raw bytes, filling a buffer.
    ///
    /// # Arguments
    /// * `out` - the buffer; its length is how many bytes are read.
    ///
    /// # Returns
    /// True if there were enough bytes left; otherwise the reader is marked as failed.
    pub fn bytes_into(&mut self, out: &mut [u8]) -> bool {
        if !self.ok || out.len() > self.remaining() {
            self.ok = false;
            out.fill(0);
            return false;
        }
        out.copy_from_slice(&self.bytes[self.pos..self.pos + out.len()]);
        self.pos += out.len();
        true
    }

    /// Reads one byte.
    ///
    /// # Returns
    /// The byte, or 0 if the read failed.
    pub fn u8(&mut self) -> u8 {
        let mut b = [0u8; 1];
        self.bytes_into(&mut b);
        b[0]
    }

    /// Reads a 32-bit number.
    ///
    /// # Returns
    /// The number, or 0 if the read failed.
    pub fn u32(&mut self) -> u32 {
        let mut b = [0u8; 4];
        self.bytes_into(&mut b);
        u32::from_le_bytes(b)
    }

    /// Reads a number written by Writer::varint().
    ///
    /// # Returns
    /// The number, or 0 if the read failed.
    pub fn varint(&mut self) -> u64 {
        let mut v = 0u64;
        let mut shift = 0;
        while shift < 64 {
            let b = self.u8();
            v |= ((b & 0x7f) as u64) << shift;
            if b & 0x80 == 0 {
                return v;
            }
            shift += 7;
        }
        self.ok = false;
        0
    }

    /// Reads how many items follow, failing if the count is larger than the remaining data could hold.
    ///
    /// # Returns
    /// The count, or 0 if the read failed.
    pub fn count(&mut self) -> usize {
        let n = self.varint();
        if n > self.remaining() as u64 + 65536 {
            self.ok = false;
        }
        if self.ok {
            n as usize
        } else {
            0
        }
    }

    /// Reads bytes as a view into the message, without copying them.
    ///
    /// # Arguments
    /// * `n` - how many bytes to read.
    ///
    /// # Returns
    /// The bytes, or an empty view if the read failed.
    pub fn view(&mut self, n: usize) -> &'a [u8] {
        if !self.ok || n > self.remaining() {
            self.ok = false;
            return &[];
        }
        let v = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        v
    }

    /// Reads a game object written by Writer::object().
    ///
    /// # Returns
    /// The object, or nil if the read failed.
    pub fn object(&mut self) -> Value {
        let i = self.varint() as usize;
        if !self.ok || self.objects.is_nil() || i + 2 > self.objects.length().max(0) as usize {
            self.ok = false;
            return Value::nil();
        }
        self.objects.field(i as i32 + 2)
    }

    /// Marks the reader as failed, for example when a Codec finds invalid data.
    pub fn fail(&mut self) {
        self.ok = false;
    }

    /// Whether every read so far succeeded.
    ///
    /// # Returns
    /// True if nothing has failed.
    pub fn ok(&self) -> bool {
        self.ok
    }

    /// Whether every read succeeded and the whole message was read.
    ///
    /// # Returns
    /// True if the message was read completely and correctly.
    pub fn done(&self) -> bool {
        self.ok && self.pos == self.bytes.len()
    }

    /// How many bytes are left to read.
    ///
    /// # Returns
    /// The byte count.
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
}

/// How a type is turned into bytes and back. Numbers, strings, Vec, Option, the math types and
/// game objects implement it, and #[derive(atl::Message)] implements it for a plain struct, field
/// by field in declaration order.
///
/// To send a type of your own another way, implement Codec for it: write(), read() and schema().
pub trait Codec: Sized {
    /// Writes a value.
    ///
    /// # Arguments
    /// * `w` - the writer to append to.
    fn write(&self, w: &mut Writer);

    /// Reads a value, in the order write() wrote it.
    ///
    /// # Arguments
    /// * `r` - the reader to read from.
    ///
    /// # Returns
    /// The value; zeros if the reader failed.
    fn read(r: &mut Reader) -> Self;

    /// The type's layout hash: its name and every field's type, so a change to the struct changes it.
    ///
    /// # Returns
    /// The hash.
    fn schema() -> u32;
}

/// A typed message or saved state: a struct with #[derive(atl::Message)].
pub trait Message: Codec + 'static {}

/// Booleans as one byte.
impl Codec for bool {
    fn write(&self, w: &mut Writer) {
        w.u8(*self as u8);
    }
    fn read(r: &mut Reader) -> Self {
        r.u8() != 0
    }
    fn schema() -> u32 {
        fnv("bool")
    }
}
/// Other numbers as their raw little-endian bytes.
macro_rules! raw_codec {
    ($($t:ty),*) => {$(
        impl Codec for $t {
            fn write(&self, w: &mut Writer) {
                w.bytes(&self.to_le_bytes());
            }
            fn read(r: &mut Reader) -> Self {
                let mut b = [0u8; core::mem::size_of::<$t>()];
                r.bytes_into(&mut b);
                <$t>::from_le_bytes(b)
            }
            fn schema() -> u32 {
                fnv(stringify!($t))
            }
        }
    )*};
}
raw_codec!(u8, i8, u16, i16, u32, i32, u64, i64, f32, f64);

/// Strings as a length and the bytes.
impl Codec for String {
    fn write(&self, w: &mut Writer) {
        w.varint(self.len() as u64);
        w.bytes(self.as_bytes());
    }
    fn read(r: &mut Reader) -> Self {
        let n = r.count();
        let bytes = r.view(n);
        match core::str::from_utf8(bytes) {
            Ok(s) => String::from(s),
            Err(_) => {
                r.fail();
                String::new()
            }
        }
    }
    fn schema() -> u32 {
        fnv("string")
    }
}
/// Vectors as a count and the elements.
impl<T: Codec> Codec for Vec<T> {
    fn write(&self, w: &mut Writer) {
        w.varint(self.len() as u64);
        for e in self {
            e.write(w);
        }
    }
    fn read(r: &mut Reader) -> Self {
        let n = r.count();
        let mut v = Vec::with_capacity(n.min(4096));
        for _ in 0..n {
            if !r.ok() {
                break;
            }
            v.push(T::read(r));
        }
        v
    }
    fn schema() -> u32 {
        mix(fnv("vector"), T::schema())
    }
}
/// Optionals as a presence byte and, if present, the value.
impl<T: Codec> Codec for Option<T> {
    fn write(&self, w: &mut Writer) {
        match self {
            Some(v) => {
                w.u8(1);
                v.write(w);
            }
            None => w.u8(0),
        }
    }
    fn read(r: &mut Reader) -> Self {
        if r.u8() == 0 {
            None
        } else {
            Some(T::read(r))
        }
    }
    fn schema() -> u32 {
        mix(fnv("optional"), T::schema())
    }
}
/// Game objects (and raw Values) travel beside the bytes and are written as an index.
impl Codec for Value {
    fn write(&self, w: &mut Writer) {
        let i = w.object(self.clone());
        w.varint(i as u64);
    }
    fn read(r: &mut Reader) -> Self {
        r.object()
    }
    fn schema() -> u32 {
        fnv("value")
    }
}

/// A message type's name hash, layout hash and printable name.
#[derive(Clone, Copy, Debug)]
pub struct TypeInfo {
    pub name: u32,
    pub schema: u32,
    pub display: &'static str,
}

static REGISTRY: Global<Vec<TypeInfo>> = Global::new(Vec::new());

/// The TypeInfo of a message type.
///
/// # Returns
/// The type's name hash, layout hash and name.
pub fn type_info<M: Message>() -> TypeInfo {
    TypeInfo { name: fnv(type_name::<M>()), schema: M::schema(), display: type_name::<M>() }
}

/// Registers a message type, so a receiver can name it in error messages.
///
/// # Returns
/// The type's name hash, layout hash and printable name.
pub fn register<M: Message>() -> TypeInfo {
    let info = type_info::<M>();
    let list = unsafe { REGISTRY.get() };
    if !list.iter().any(|t| t.name == info.name) {
        list.push(info);
    }
    info
}

/// Looks up a registered message type by its name hash.
///
/// # Arguments
/// * `name` - the name hash, from a message's first 4 bytes.
///
/// # Returns
/// The type, or None if none is registered with that hash.
pub fn find_type(name: u32) -> Option<TypeInfo> {
    unsafe { REGISTRY.get() }.iter().find(|t| t.name == name).copied()
}

/// True when this build sends COBS (the default) rather than base64.
pub const COBS: bool = !cfg!(feature = "wire-base64");
/// Prefix of a whole message / of one chunk of a split message.
pub const PREFIX: &str = if COBS { "@atl2:" } else { "@atl1:" };
pub const CHUNK_PREFIX: &str = if COBS { "@atlc:" } else { "@atlk:" };
/// The method names the SDK receives typed messages under, on the server and client.
pub const SERVER_INBOX: &str = "__atl_sv";
pub const CLIENT_INBOX: &str = "__atl_cl";
/// Encoded bytes per packet, keeping each packet under NETWORK_PACKET_LIMIT once encoded.
pub const CHUNK_BYTES: usize = if COBS { 60000 } else { 45000 };
/// The largest message that can be sent split into packets (1 MiB).
pub const MAX_MESSAGE_BYTES: usize = 1 << 20;

/// Turns bytes into prefix + COBS or base64 text.
fn wrap(bytes: &[u8], prefix: &str, cobs: bool) -> Value {
    let raw = Value::adopt(unsafe { sys::val_string(bytes.as_ptr(), bytes.len() as i32) });
    let n = prefix.len() as i32;
    Value::adopt(unsafe {
        if cobs {
            sys::val_cobs_encode(raw.handle(), prefix.as_ptr(), n)
        } else {
            sys::val_base64_encode(raw.handle(), prefix.as_ptr(), n)
        }
    })
}
/// Pairs the text with its game objects as {text, object1, ...}, or returns the text alone.
fn with_objects(text: Value, objects: &[Value]) -> Value {
    if objects.is_empty() {
        return text;
    }
    let t = Value::table();
    t.set(1, &text);
    for (i, o) in objects.iter().enumerate() {
        t.set(i as i32 + 2, o);
    }
    t
}
static TRANSFER_ID: Global<u32> = Global::new(0);
/// A new id for a split transfer.
fn next_transfer_id() -> u32 {
    let id = unsafe { TRANSFER_ID.get() };
    *id = id.wrapping_add(1);
    *id
}

/// Encodes a message: its type's name hash, its layout hash, then its fields.
///
/// # Arguments
/// * `msg` - the message.
///
/// # Returns
/// The writer holding the bytes and game objects.
pub fn encode_message<M: Message>(msg: &M) -> Writer {
    let t = register::<M>();
    let mut w = Writer::new();
    w.u32(t.name);
    w.u32(t.schema);
    msg.write(&mut w);
    w
}

/// How many bytes a message takes once encoded, before COBS or base64. Compare it with kChunkBytes.
///
/// # Arguments
/// * `msg` - the message.
///
/// # Returns
/// The size in bytes.
pub fn encoded_size<M: Message>(msg: &M) -> usize {
    encode_message(msg).buffer().len()
}

/// How many packets a message needs once encoded.
///
/// # Arguments
/// * `encoded` - the message's size, in bytes.
///
/// # Returns
/// The packet count.
pub const fn packet_count_for(encoded: usize) -> usize {
    if encoded <= CHUNK_BYTES {
        1
    } else {
        encoded.div_ceil(CHUNK_BYTES)
    }
}

/// How many network packets a message needs when sent.
///
/// # Arguments
/// * `msg` - the message.
///
/// # Returns
/// The number of packets.
pub fn packet_count<M: Message>(msg: &M) -> usize {
    packet_count_for(encoded_size(msg))
}

/// Encodes a message as one value, however big. Used for storage, which has no packet limit.
///
/// # Arguments
/// * `msg` - the message.
///
/// # Returns
/// The encoded value, ready to store.
pub fn pack<M: Message>(msg: &M) -> Value {
    let w = encode_message(msg);
    with_objects(wrap(w.buffer(), "@atl1:", false), w.objects())
}

/// Encodes a message as the network payloads to send. Messages over kChunkBytes are split into
/// several chunks; game objects travel with the last one.
///
/// # Arguments
/// * `msg` - the message.
/// * `action` - what's sending it, such as "send", for the error logged if it's too big.
///
/// # Returns
/// The payloads, or none if the message is over kMaxMessageBytes.
pub fn packets<M: Message>(msg: &M, action: &str) -> Vec<Value> {
    let w = encode_message(msg);
    let bytes = w.buffer();
    let mut out = Vec::new();
    if bytes.len() <= CHUNK_BYTES {
        out.push(with_objects(wrap(bytes, PREFIX, COBS), w.objects()));
        return out;
    }
    if bytes.len() > MAX_MESSAGE_BYTES {
        sys::error_str(&alloc::format!(
            "{}: {} is {} bytes encoded, over the {}-byte message limit; not sent",
            action,
            type_name::<M>(),
            bytes.len(),
            MAX_MESSAGE_BYTES
        ));
        return out;
    }
    let id = next_transfer_id();
    let count = packet_count_for(bytes.len()) as u32;
    for i in 0..count {
        let offset = i as usize * CHUNK_BYTES;
        let mut chunk = Writer::new();
        chunk.u32(id);
        chunk.u32(i);
        chunk.u32(count);
        chunk.bytes(&bytes[offset..(offset + CHUNK_BYTES).min(bytes.len())]);
        let text = wrap(chunk.buffer(), CHUNK_PREFIX, COBS);
        out.push(if i + 1 == count { with_objects(text, w.objects()) } else { text });
    }
    out
}

/// What a received payload is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacketKind {
    None,
    Whole,
    Chunk,
}

/// A decoded payload: its kind, its bytes, and the table holding its game objects.
pub struct Packet {
    pub kind: PacketKind,
    pub bytes: Vec<u8>,
    pub objects: Value,
}

/// Recognizes a received payload and decodes it, in either format (COBS or base64).
///
/// # Arguments
/// * `payload` - the received value.
///
/// # Returns
/// The payload's kind, bytes and game objects; kind None if it isn't a message.
pub fn read_packet(payload: &Value) -> Packet {
    let mut p = Packet { kind: PacketKind::None, bytes: Vec::new(), objects: Value::nil() };
    let table = payload.kind() == Type::Table;
    let text = if table { payload.field(1) } else { payload.clone() };
    const FORMATS: [(&str, PacketKind, bool); 4] = [
        ("@atl1:", PacketKind::Whole, false),
        ("@atlk:", PacketKind::Chunk, false),
        ("@atl2:", PacketKind::Whole, true),
        ("@atlc:", PacketKind::Chunk, true),
    ];
    // This build's own format is tried first.
    for i in 0..4 {
        let (prefix, kind, cobs) = FORMATS[if COBS { (i + 2) % 4 } else { i }];
        let n = prefix.len() as i32;
        let bytes = Value::adopt(unsafe {
            if cobs {
                sys::val_cobs_decode(text.handle(), prefix.as_ptr(), n)
            } else {
                sys::val_base64_decode(text.handle(), prefix.as_ptr(), n)
            }
        });
        if bytes.is_nil() {
            continue;
        }
        p.kind = kind;
        p.bytes = bytes.to_bytes();
        if table {
            p.objects = payload.clone();
        }
        break;
    }
    p
}

/// Outcome of adding a chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssembleResult {
    Pending,
    Complete,
    Error,
}

struct Partial {
    sender: Value,
    id: u32,
    count: u32,
    next: u32,
    bytes: Vec<u8>,
}

/// Reassembles split messages. Packets from one sender arrive in order, so a new transfer from a
/// sender abandons that sender's unfinished one.
#[derive(Default)]
pub struct Assembler {
    parts: Vec<Partial>,
}

impl Assembler {
    /// Adds one chunk of a split message.
    ///
    /// # Arguments
    /// * `sender` - who sent the chunk.
    /// * `chunk` - the chunk's bytes.
    /// * `out` - receives the whole message's bytes when the last chunk arrives.
    ///
    /// # Returns
    /// Pending while more chunks are expected, Complete when `out` is filled, Error if the chunk was
    /// out of order or invalid.
    pub fn add(&mut self, sender: &Value, chunk: &[u8], out: &mut Vec<u8>) -> AssembleResult {
        let mut r = Reader::new(chunk, Value::nil());
        let id = r.u32();
        let index = r.u32();
        let count = r.u32();
        let at = self.parts.iter().position(|p| p.sender == *sender);
        if !r.ok() || count < 2 || index >= count || count as usize > packet_count_for(MAX_MESSAGE_BYTES) {
            return self.drop_part(at);
        }
        let at = if index == 0 {
            let fresh = Partial { sender: sender.clone(), id, count, next: 0, bytes: Vec::new() };
            match at {
                Some(i) => {
                    self.parts[i] = fresh;
                    i
                }
                None => {
                    self.parts.push(fresh);
                    self.parts.len() - 1
                }
            }
        } else {
            match at {
                Some(i) if self.parts[i].id == id && self.parts[i].next == index && self.parts[i].count == count => i,
                _ => return self.drop_part(at),
            }
        };
        let rest = r.remaining();
        let part = &mut self.parts[at];
        part.bytes.extend_from_slice(r.view(rest));
        part.next += 1;
        if part.next < part.count {
            return AssembleResult::Pending;
        }
        *out = core::mem::take(&mut part.bytes);
        self.parts.swap_remove(at);
        AssembleResult::Complete
    }

    fn drop_part(&mut self, at: Option<usize>) -> AssembleResult {
        if let Some(i) = at {
            self.parts.swap_remove(i);
        }
        AssembleResult::Error
    }
}

/// Why unpack_as failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpackError {
    NotPacked,
    OtherType,
    OtherDefinition,
    Malformed,
}

/// Decodes a stored or received value as a message of type M.
///
/// # Arguments
/// * `payload` - the value, as made by pack() or packets().
///
/// # Returns
/// The message, or the reason it isn't a message of this type and definition.
pub fn unpack_as<M: Message>(payload: &Value) -> Result<M, UnpackError> {
    let p = read_packet(payload);
    if p.kind != PacketKind::Whole {
        return Err(UnpackError::NotPacked);
    }
    let t = type_info::<M>();
    let mut r = Reader::new(&p.bytes, p.objects.clone());
    let name = r.u32();
    let schema = r.u32();
    if name != t.name {
        return Err(UnpackError::OtherType);
    }
    if schema != t.schema {
        return Err(UnpackError::OtherDefinition);
    }
    let msg = M::read(&mut r);
    if !r.done() {
        return Err(UnpackError::Malformed);
    }
    Ok(msg)
}
