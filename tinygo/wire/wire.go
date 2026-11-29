// atl/wire: the binary encoding of typed network messages and saved state.
// Copyright (c) 2026 The ATL Team.

package wire

import (
	"encoding/binary"
	"math"
	"reflect"

	"atl"
	"atl/sys"
)

// Hashes text with the FNV-1a hash. Used for the type and layout hashes at the start of each
// message.
//
// Parameters:
//   - s: the text to hash.
//
// Returns: the hash.
func Fnv(s string) uint32 {
	h := uint32(2166136261)
	for i := 0; i < len(s); i++ {
		h = (h ^ uint32(s[i])) * 16777619
	}
	return h
}

// Combines a hash with another value, to build one hash from several parts.
//
// Parameters:
//   - h: the hash so far.
//   - v: the value to add.
//
// Returns: the combined hash.
func Mix(h, v uint32) uint32 { return (h^v)*16777619 + 0x9e3779b9 }

// The compiler's name for a type, as used in log messages, for example "lamp.State".
//
// Parameters:
//   - t: the type.
//
// Returns: the type's name.
func TypeName(t reflect.Type) string { return t.String() }

// Builds a message's bytes. Game objects in the message are stored separately and written as an
// index.
type Writer struct {
	buf     []byte
	objects []atl.Value
}

// Appends raw bytes.
//
// Parameters:
//   - p: the bytes to append.
func (w *Writer) Bytes(p []byte) { w.buf = append(w.buf, p...) }

// Appends one byte.
//
// Parameters:
//   - v: the byte.
func (w *Writer) U8(v uint8) { w.buf = append(w.buf, v) }

// Appends a 32-bit number as 4 bytes.
//
// Parameters:
//   - v: the number.
func (w *Writer) U32(v uint32) { w.buf = binary.LittleEndian.AppendUint32(w.buf, v) }

// Appends a number in a variable-length form: small numbers take fewer bytes.
//
// Parameters:
//   - v: the number.
func (w *Writer) Varint(v uint64) {
	for v >= 0x80 {
		w.U8(uint8(v) | 0x80)
		v >>= 7
	}
	w.U8(uint8(v))
}

// Stores a game object (a Shape, Player, ...) next to the bytes, so the game can send it as an
// object.
//
// Parameters:
//   - v: the game object to store, such as a Shape or Player.
//
// Returns: its index, which the caller writes into the bytes in its place.
func (w *Writer) Object(v atl.Value) int {
	w.objects = append(w.objects, v)
	return len(w.objects) - 1
}

// The bytes written so far.
//
// Returns: the bytes.
func (w *Writer) Buffer() []byte { return w.buf }

// The game objects stored so far, in index order.
//
// Returns: the objects.
func (w *Writer) Objects() []atl.Value { return w.objects }

// Reads a message's bytes. A read past the end or of invalid data marks the reader as failed
// instead of stopping the mod; failed reads give zeros. Check Ok() or Done() when finished.
type Reader struct {
	bytes   []byte
	objects atl.Value
	pos     int
	failed  bool
}

// Starts reading a message.
//
// Parameters:
//   - bytes: the message's bytes.
//   - objects: the payload table holding the game objects the message refers to.
//
// Returns: the reader.
func NewReader(bytes []byte, objects atl.Value) *Reader {
	return &Reader{bytes: bytes, objects: objects}
}

// Reads raw bytes.
//
// Parameters:
//   - n: how many bytes to read.
//
// Returns: the bytes, or n zero bytes if there weren't enough left (the reader is then marked as
// failed).
func (r *Reader) Bytes(n int) []byte {
	if r.failed || n > r.Remaining() {
		r.failed = true
		return make([]byte, n)
	}
	b := r.bytes[r.pos : r.pos+n]
	r.pos += n
	return b
}

// Reads one byte.
//
// Returns: the byte, or 0 if the read failed.
func (r *Reader) U8() uint8 { return r.Bytes(1)[0] }

// Reads a 32-bit number.
//
// Returns: the number, or 0 if the read failed.
func (r *Reader) U32() uint32 { return binary.LittleEndian.Uint32(r.Bytes(4)) }

// Reads a number written by Writer.Varint().
//
// Returns: the number, or 0 if the read failed.
func (r *Reader) Varint() uint64 {
	var v uint64
	for shift := 0; shift < 64; shift += 7 {
		b := r.U8()
		v |= uint64(b&0x7f) << shift
		if b&0x80 == 0 {
			return v
		}
	}
	r.failed = true
	return 0
}

// Reads how many items follow, failing if the count is larger than the remaining data could hold.
//
// Returns: the count, or 0 if the read failed.
func (r *Reader) Count() int {
	n := r.Varint()
	if n > uint64(r.Remaining())+65536 {
		r.failed = true
	}
	if r.failed {
		return 0
	}
	return int(n)
}

// Reads a game object written by Writer.Object().
//
// Returns: the object, or nil if the read failed.
func (r *Reader) Object() atl.Value {
	i := int(r.Varint())
	if r.failed || r.objects.IsNil() || i+2 > r.objects.Len() {
		r.failed = true
		return atl.Value{}
	}
	return r.objects.Index(i + 2)
}

// Marks the reader as failed, for example when a Codec finds invalid data.
func (r *Reader) Fail() { r.failed = true }

// Whether every read so far succeeded.
//
// Returns: true if nothing has failed.
func (r *Reader) Ok() bool { return !r.failed }

// Whether every read succeeded and the whole message was read.
//
// Returns: true if the message was read completely and correctly.
func (r *Reader) Done() bool { return !r.failed && r.pos == len(r.bytes) }

// How many bytes are left to read.
//
// Returns: the byte count.
func (r *Reader) Remaining() int { return len(r.bytes) - r.pos }

// How a type is turned into bytes. Numbers, strings, slices, maps, pointers, the math types, game
// objects and plain structs (field by field, in declaration order) are handled for you.
//
// To send a type of your own another way, implement Codec on it and Decoder on its pointer.
type Codec interface {
	// Writes the value to a message.
	//
	// Parameters:
	//   - w: the message being written.
	WireEncode(w *Writer)

	// A hash of the type's layout. Change it whenever the encoding changes, so an old save or a client
	// on another version is recognized.
	//
	// Returns: the hash; wire.Fnv("name") of a fixed name is enough.
	WireSchema() uint32
}

// The decoding half of Codec: implement it on a pointer to the type.
type Decoder interface {
	// Reads the value back from a message, in the order WireEncode wrote it.
	//
	// Parameters:
	//   - r: the message being read.
	WireDecode(r *Reader)
}

var valueType = reflect.TypeOf(atl.Value{})

// Writes a value with its type's Codec.
//
// Parameters:
//   - w: the writer to append to.
//   - v: the value.
func Encode(w *Writer, v any) { encodeValue(w, reflect.ValueOf(v)) }

// Reads a value with its type's Codec.
//
// Parameters:
//   - r: the reader to read from.
//   - p: where to put the value.
func Decode(r *Reader, p any) { decodeValue(r, reflect.ValueOf(p).Elem()) }

func encodeValue(w *Writer, v reflect.Value) {
	t := v.Type()
	if t == valueType {
		w.Varint(uint64(w.Object(v.Interface().(atl.Value))))
		return
	}
	if c, ok := v.Interface().(Codec); ok {
		c.WireEncode(w)
		return
	}
	if o, ok := v.Interface().(atl.Wrapper); ok {
		w.Varint(uint64(w.Object(o.Value())))
		return
	}
	switch t.Kind() {
	case reflect.Bool:
		if v.Bool() {
			w.U8(1)
		} else {
			w.U8(0)
		}
	case reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64, reflect.Int:
		w.buf = appendInt(w.buf, uint64(v.Int()), int(t.Size()))
	case reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uint, reflect.Uintptr:
		w.buf = appendInt(w.buf, v.Uint(), int(t.Size()))
	case reflect.Float32:
		w.U32(math.Float32bits(float32(v.Float())))
	case reflect.Float64:
		w.buf = binary.LittleEndian.AppendUint64(w.buf, math.Float64bits(v.Float()))
	case reflect.String:
		s := v.String()
		w.Varint(uint64(len(s)))
		w.buf = append(w.buf, s...)
	case reflect.Slice, reflect.Array:
		if t.Kind() == reflect.Slice {
			w.Varint(uint64(v.Len()))
		}
		for i := 0; i < v.Len(); i++ {
			encodeValue(w, v.Index(i))
		}
	case reflect.Pointer:
		if v.IsNil() {
			w.U8(0)
			return
		}
		w.U8(1)
		encodeValue(w, v.Elem())
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			encodeValue(w, v.Field(i))
		}
	default:
		unsupported(t)
	}
}

func decodeValue(r *Reader, v reflect.Value) {
	t := v.Type()
	if t == valueType {
		v.Set(reflect.ValueOf(r.Object()))
		return
	}
	p := v.Addr().Interface()
	if d, ok := p.(Decoder); ok {
		d.WireDecode(r)
		return
	}
	if o, ok := p.(atl.FromLua); ok {
		if _, ok := v.Interface().(atl.Wrapper); ok {
			o.FromLua(r.Object())
			return
		}
	}
	switch t.Kind() {
	case reflect.Bool:
		v.SetBool(r.U8() != 0)
	case reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64, reflect.Int:
		n := int(t.Size())
		u := readInt(r.Bytes(n))
		v.SetInt(int64(u<<(64-8*n)) >> (64 - 8*n))
	case reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uint, reflect.Uintptr:
		v.SetUint(readInt(r.Bytes(int(t.Size()))))
	case reflect.Float32:
		v.SetFloat(float64(math.Float32frombits(r.U32())))
	case reflect.Float64:
		v.SetFloat(math.Float64frombits(binary.LittleEndian.Uint64(r.Bytes(8))))
	case reflect.String:
		v.SetString(string(r.Bytes(r.Count())))
	case reflect.Slice:
		n := r.Count()
		s := reflect.MakeSlice(t, n, n)
		for i := 0; i < n && r.Ok(); i++ {
			decodeValue(r, s.Index(i))
		}
		v.Set(s)
	case reflect.Array:
		for i := 0; i < v.Len(); i++ {
			decodeValue(r, v.Index(i))
		}
	case reflect.Pointer:
		if r.U8() == 0 {
			v.Set(reflect.Zero(t))
			return
		}
		e := reflect.New(t.Elem())
		decodeValue(r, e.Elem())
		v.Set(e)
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			decodeValue(r, v.Field(i))
		}
	default:
		unsupported(t)
	}
}

// True for game object types: they embed atl.Object.
func isObject(t reflect.Type) bool {
	_, from := reflect.New(t).Interface().(atl.FromLua)
	_, wrapper := reflect.Zero(t).Interface().(atl.Wrapper)
	return from && wrapper
}

func appendInt(b []byte, v uint64, n int) []byte {
	for i := 0; i < n; i++ {
		b = append(b, byte(v>>(8*i)))
	}
	return b
}

func readInt(b []byte) uint64 {
	var v uint64
	for i := range b {
		v |= uint64(b[i]) << (8 * i)
	}
	return v
}

func unsupported(t reflect.Type) {
	sys.AbortStr("atl/wire: a " + t.String() + " can't be sent. Use a struct of supported fields, or implement wire.Codec")
}

var schemas = map[reflect.Type]uint32{}

// The layout hash of a type, worked out once. Messages carry it so a receiver can tell an older or
// newer definition of the struct apart.
//
// Parameters:
//   - t: the type.
//
// Returns: the hash.
func SchemaOf(t reflect.Type) uint32 {
	if h, ok := schemas[t]; ok {
		return h
	}
	h := schema(t)
	schemas[t] = h
	return h
}

func schema(t reflect.Type) uint32 {
	if t == valueType {
		return Fnv("value")
	}
	if c, ok := reflect.Zero(t).Interface().(Codec); ok {
		return c.WireSchema()
	}
	if isObject(t) {
		return Mix(Fnv("object"), Fnv(TypeName(t)))
	}
	switch t.Kind() {
	case reflect.String:
		return Fnv("string")
	case reflect.Slice:
		return Mix(Fnv("vector"), SchemaOf(t.Elem()))
	case reflect.Array:
		return Mix(Mix(Fnv("array"), uint32(t.Len())), SchemaOf(t.Elem()))
	case reflect.Pointer:
		return Mix(Fnv("optional"), SchemaOf(t.Elem()))
	case reflect.Struct:
		h := Fnv(TypeName(t))
		for i := 0; i < t.NumField(); i++ {
			h = Mix(h, SchemaOf(t.Field(i).Type))
		}
		return h
	case reflect.Bool, reflect.Float32, reflect.Float64:
		return Fnv(t.Kind().String())
	case reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64, reflect.Int,
		reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uint, reflect.Uintptr:
		return Mix(Fnv(t.Kind().String()), uint32(t.Size()))
	}
	unsupported(t)
	return 0
}

// A message type's name hash, layout hash and printable name.
type TypeInfo struct {
	Name    uint32
	Schema  uint32
	Display string
}

// Every message type this module has sent or registered.
var registry = map[reflect.Type]*TypeInfo{}

// The name and layout hashes of a message type. Registers the type, so a receiver can name it in
// error messages.
//
// Parameters:
//   - t: the message type.
//
// Returns: the type's info.
func TypeInfoOf(t reflect.Type) *TypeInfo {
	if info, ok := registry[t]; ok {
		return info
	}
	CheckMessage(t)
	info := &TypeInfo{Name: Fnv(TypeName(t)), Schema: SchemaOf(t), Display: TypeName(t)}
	registry[t] = info
	return info
}

// Looks up a registered message type by its name hash.
//
// Parameters:
//   - name: the name hash, from a message's first 4 bytes.
//
// Returns: the type, or nil if none is registered with that hash.
func FindType(name uint32) *TypeInfo {
	for _, t := range registry {
		if t.Name == name {
			return t
		}
	}
	return nil
}

// Stops the mod with an error if t isn't a plain struct, the only kind of type a message can be.
//
// Parameters:
//   - t: the message type.
func CheckMessage(t reflect.Type) {
	if t.Kind() != reflect.Struct || isObject(t) {
		sys.AbortStr("atl/wire: a network message is a plain struct (e.g. type Toggle struct{} or type State struct{ On bool }), not a " + t.String())
	}
	for i := 0; i < t.NumField(); i++ {
		if !t.Field(i).IsExported() {
			sys.AbortStr("atl/wire: " + t.String() + "." + t.Field(i).Name + " is unexported; message fields must be exported")
		}
	}
}

// Network messages must survive the game's network, which cuts strings at their first
// zero byte. COBS (no zero bytes, ~0.4% larger) is the default; the atl_wire_base64 build
// tag sends base64 (+33%) instead. Receivers read both. Saved state (Pack) always uses base64.

// Prefix of a whole message / of one chunk of a split message.
var (
	Prefix      = pick("@atl2:", "@atl1:")
	ChunkPrefix = pick("@atlc:", "@atlk:")
)

// The method names the SDK receives typed messages under, on the server and client.
const (
	ServerInbox = "__atl_sv"
	ClientInbox = "__atl_cl"
)

// Encoded bytes per packet, keeping each packet under sys.NetworkPacketLimit once encoded.
var ChunkBytes = pick(60000, 45000)

// The largest message that can be sent split into packets (1 MiB).
const MaxMessageBytes = 1 << 20

func pick[T any](cobsValue, base64Value T) T {
	if Cobs {
		return cobsValue
	}
	return base64Value
}

// Turns bytes into prefix + COBS or base64 text.
func wrap(bytes []byte, prefix string, cobs bool) atl.Value {
	raw := atl.ValueOf(string(bytes))
	if cobs {
		return atl.Adopt(sys.ValCobsEncode(raw.Handle(), sys.Str(prefix), int32(len(prefix))))
	}
	return atl.Adopt(sys.ValBase64Encode(raw.Handle(), sys.Str(prefix), int32(len(prefix))))
}

// Pairs the text with its game objects as {text, object1, ...}, or returns the text alone.
func withObjects(text atl.Value, objects []atl.Value) atl.Value {
	if len(objects) == 0 {
		return text
	}
	t := atl.Table()
	t.SetIndex(1, text)
	for i, o := range objects {
		t.SetIndex(i+2, o)
	}
	return t
}

var transferID uint32

// Encodes a message: its type's name hash, its layout hash, then its fields.
//
// Parameters:
//   - msg: the message.
//
// Returns: the writer holding the bytes and game objects.
func EncodeMessage(msg any) *Writer {
	t := TypeInfoOf(reflect.TypeOf(msg))
	w := &Writer{}
	w.U32(t.Name)
	w.U32(t.Schema)
	Encode(w, msg)
	return w
}

// How many bytes a message takes once encoded, before COBS or base64. Compare it with kChunkBytes.
//
// Parameters:
//   - msg: the message.
//
// Returns: the size in bytes.
func EncodedSize(msg any) int { return len(EncodeMessage(msg).Buffer()) }

// How many network packets a message of a given encoded size needs.
//
// Parameters:
//   - encoded: the encoded size, from EncodedSize().
//
// Returns: the number of packets.
func PacketCount(encoded int) int {
	if encoded <= ChunkBytes {
		return 1
	}
	return (encoded + ChunkBytes - 1) / ChunkBytes
}

// Encodes a message as one value, however big. Used for storage, which has no packet limit.
//
// Parameters:
//   - msg: the message.
//
// Returns: the encoded value, ready to store.
func Pack(msg any) atl.Value {
	w := EncodeMessage(msg)
	return withObjects(wrap(w.Buffer(), "@atl1:", false), w.Objects())
}

// Encodes a message as the network payloads to send. Messages over kChunkBytes are split into
// several chunks; game objects travel with the last one.
//
// Parameters:
//   - msg: the message.
//   - action: what's sending it, such as "send", for the error logged if it's too big.
//
// Returns: the payloads, or none if the message is over kMaxMessageBytes.
func Packets(msg any, action string) []atl.Value {
	w := EncodeMessage(msg)
	bytes := w.Buffer()
	if len(bytes) <= ChunkBytes {
		return []atl.Value{withObjects(wrap(bytes, Prefix, Cobs), w.Objects())}
	}
	if len(bytes) > MaxMessageBytes {
		sys.ErrorStr(atl.Format("{}: {} is {} bytes encoded, over the {}-byte message limit; not sent", action,
			TypeInfoOf(reflect.TypeOf(msg)).Display, len(bytes), MaxMessageBytes))
		return nil
	}
	transferID++
	count := PacketCount(len(bytes))
	out := make([]atl.Value, 0, count)
	for i := 0; i < count; i++ {
		offset := i * ChunkBytes
		chunk := &Writer{}
		chunk.U32(transferID)
		chunk.U32(uint32(i))
		chunk.U32(uint32(count))
		chunk.Bytes(bytes[offset:min(offset+ChunkBytes, len(bytes))])
		text := wrap(chunk.Buffer(), ChunkPrefix, Cobs)
		if i+1 == count {
			text = withObjects(text, w.Objects())
		}
		out = append(out, text)
	}
	return out
}

// What a received payload is.
type PacketKind int

const (
	PacketNone PacketKind = iota
	PacketWhole
	PacketChunk
)

// A decoded payload: its kind, its bytes, and the table holding its game objects.
type Packet struct {
	Kind    PacketKind
	Bytes   []byte
	Objects atl.Value
}

// One payload format.
type format struct {
	prefix string
	kind   PacketKind
	cobs   bool
}

var formats = [4]format{
	{"@atl1:", PacketWhole, false}, {"@atlk:", PacketChunk, false},
	{"@atl2:", PacketWhole, true}, {"@atlc:", PacketChunk, true},
}

// Recognizes a received payload and decodes it, in either format (COBS or base64).
//
// Parameters:
//   - payload: the received value.
//
// Returns: the payload's kind, bytes and game objects; kind None if it isn't a message.
func ReadPacket(payload atl.Value) Packet {
	var p Packet
	table := payload.Is(atl.TypeTable)
	text := payload
	if table {
		text = payload.Index(1)
	}
	for i := 0; i < 4; i++ {
		// This build's own format is tried first.
		f := formats[i]
		if Cobs {
			f = formats[(i+2)%4]
		}
		n := int32(len(f.prefix))
		var h int32
		if f.cobs {
			h = sys.ValCobsDecode(text.Handle(), sys.Str(f.prefix), n)
		} else {
			h = sys.ValBase64Decode(text.Handle(), sys.Str(f.prefix), n)
		}
		bytes := atl.Adopt(h)
		if bytes.IsNil() {
			continue
		}
		p.Kind = f.kind
		p.Bytes = []byte(bytes.String())
		if table {
			p.Objects = payload
		}
		break
	}
	return p
}

// Outcome of adding a chunk.
type AssembleResult int

const (
	Pending AssembleResult = iota
	Complete
	Broken
)

// Reassembles split messages. Packets from one sender arrive in order, so a new transfer from a
// sender abandons that sender's unfinished one.
type Assembler struct {
	parts []partial
}

type partial struct {
	sender          atl.Value
	id, count, next uint32
	bytes           []byte
}

// Adds one chunk of a split message.
//
// Parameters:
//   - sender: who sent the chunk.
//   - chunk: the chunk's bytes.
//
// Returns: Pending while more chunks are expected, or Complete with the whole message's bytes, or
// Error if the chunk was out of order or invalid.
func (a *Assembler) Add(sender atl.Value, chunk []byte) (AssembleResult, []byte) {
	r := NewReader(chunk, atl.Value{})
	id, index, count := r.U32(), r.U32(), r.U32()
	at := a.find(sender)
	if !r.Ok() || count < 2 || index >= count || int(count) > PacketCount(MaxMessageBytes) {
		return a.drop(at), nil
	}
	if index == 0 {
		if at < 0 {
			a.parts = append(a.parts, partial{})
			at = len(a.parts) - 1
		} else {
			a.parts[at].sender.Free()
		}
		a.parts[at] = partial{sender: sender.Keep(), id: id, count: count}
	} else if at < 0 || a.parts[at].id != id || a.parts[at].next != index || a.parts[at].count != count {
		return a.drop(at), nil
	}
	part := &a.parts[at]
	part.bytes = append(part.bytes, r.Bytes(r.Remaining())...)
	part.next++
	if part.next < part.count {
		return Pending, nil
	}
	out := part.bytes
	a.remove(at)
	return Complete, out
}

func (a *Assembler) find(sender atl.Value) int {
	for i := range a.parts {
		if a.parts[i].sender.Equals(sender) {
			return i
		}
	}
	return -1
}

func (a *Assembler) remove(at int) {
	a.parts[at].sender.Free()
	last := len(a.parts) - 1
	a.parts[at] = a.parts[last]
	a.parts = a.parts[:last]
}

func (a *Assembler) drop(at int) AssembleResult {
	if at >= 0 {
		a.remove(at)
	}
	return Broken
}

// Why Unpack failed.
type UnpackError int

const (
	UnpackOk UnpackError = iota
	NotPacked
	OtherType
	OtherDefinition
	Malformed
)

// Decodes a whole payload, as Pack made it, into a message.
//
// Parameters:
//   - payload: the payload received or loaded.
//   - p: a pointer to the message struct to fill in.
//
// Returns: UnpackOk on success; otherwise why it failed, and p is left unchanged.
func Unpack(payload atl.Value, p any) UnpackError {
	pk := ReadPacket(payload)
	if pk.Kind != PacketWhole {
		return NotPacked
	}
	t := TypeInfoOf(reflect.TypeOf(p).Elem())
	r := NewReader(pk.Bytes, pk.Objects)
	name, schema := r.U32(), r.U32()
	if name != t.Name {
		return OtherType
	}
	if schema != t.Schema {
		return OtherDefinition
	}
	v := reflect.New(reflect.TypeOf(p).Elem())
	Decode(r, v.Interface())
	if !r.Done() {
		return Malformed
	}
	reflect.ValueOf(p).Elem().Set(v.Elem())
	return UnpackOk
}
