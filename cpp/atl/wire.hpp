// atl::wire: the binary encoding of typed network messages and saved state.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "math.hpp"

namespace atl::wire {

/// FNV-1a hash of a string.
constexpr uint32_t fnv(StringView s, uint32_t h = 2166136261u) {
    for (size_t i = 0; i < s.size(); i++) h = (h ^ static_cast<uint8_t>(s[i])) * 16777619u;
    return h;
}
/// Combines a hash with another value.
constexpr uint32_t mix(uint32_t h, uint32_t v) { return (h ^ v) * 16777619u + 0x9e3779b9u; }

/// The compiler's name for type T, e.g. "lamp::State".
template <class T> StringView typeName() {
    StringView f(__PRETTY_FUNCTION__, sizeof(__PRETTY_FUNCTION__) - 1);
    size_t start = 0, end = f.size();
    for (size_t i = 0; i + 4 <= f.size(); i++)
        if (f[i] == 'T' && f[i + 1] == ' ' && f[i + 2] == '=' && f[i + 3] == ' ') {
            start = i + 4;
            break;
        }
    while (end > start && f[end - 1] != ']') end--;
    return StringView(f.data() + start, end > start ? end - start - 1 : 0);
}

/// Builds a message's bytes, collecting the game objects it refers to separately.
class Writer {
public:
    /// Appends raw bytes.
    void bytes(const void *p, size_t n) { buf_.append(StringView(static_cast<const char *>(p), n)); }
    /// Appends one byte / a 32-bit integer.
    void u8(uint8_t v) { buf_.append(static_cast<char>(v)); }
    void u32(uint32_t v) { bytes(&v, 4); }
    /// Appends an unsigned integer in 7-bit variable-length form.
    void varint(uint64_t v) {
        while (v >= 0x80) {
            u8(static_cast<uint8_t>(v) | 0x80);
            v >>= 7;
        }
        u8(static_cast<uint8_t>(v));
    }
    /// Stores a game object and returns its index, to be written in its place.
    size_t object(Value v) {
        objects_.push(move(v));
        return objects_.size() - 1;
    }
    /// The bytes written so far.
    const String &buffer() const { return buf_; }
    /// The game objects referred to by index.
    const Vector<Value> &objects() const { return objects_; }

private:
    String buf_;
    Vector<Value> objects_;
};

/// Reads a message's bytes. Any read past the end or invalid data marks the
/// reader as failed instead of trapping; failed reads return zeros.
class Reader {
public:
    /// Reads `bytes`; `objects` is the payload table holding the referenced game objects.
    Reader(StringView bytes, Value objects) : bytes_(bytes), objects_(move(objects)) {}
    /// Reads n raw bytes into p.
    bool bytes(void *p, size_t n) {
        if (!ok_ || n > remaining()) {
            ok_ = false;
            memset(p, 0, n);
            return false;
        }
        memcpy(p, bytes_.data() + pos_, n);
        pos_ += n;
        return true;
    }
    /// Reads one byte / a 32-bit integer.
    uint8_t u8() {
        uint8_t v;
        bytes(&v, 1);
        return v;
    }
    uint32_t u32() {
        uint32_t v;
        bytes(&v, 4);
        return v;
    }
    /// Reads a variable-length integer.
    uint64_t varint() {
        uint64_t v = 0;
        for (int shift = 0; shift < 64; shift += 7) {
            uint8_t b = u8();
            v |= static_cast<uint64_t>(b & 0x7f) << shift;
            if (!(b & 0x80)) return v;
        }
        ok_ = false;
        return 0;
    }
    /// Reads an element count, failing if it's implausibly large for the remaining data.
    size_t count() {
        uint64_t n = varint();
        if (n > remaining() + 65536) ok_ = false;
        return ok_ ? static_cast<size_t>(n) : 0;
    }
    /// Reads n bytes as a view into the input.
    StringView view(size_t n) {
        if (!ok_ || n > remaining()) {
            ok_ = false;
            return {};
        }
        StringView v(bytes_.data() + pos_, n);
        pos_ += n;
        return v;
    }
    /// Reads a game object written by Writer::object.
    Value object() {
        size_t i = static_cast<size_t>(varint());
        if (!ok_ || objects_.isNil() || i + 2 > static_cast<size_t>(objects_.length())) {
            ok_ = false;
            return Value();
        }
        return objects_[static_cast<int>(i) + 2];
    }
    /// Marks the reader as failed.
    void fail() { ok_ = false; }
    /// True while every read has succeeded.
    bool ok() const { return ok_; }
    /// True when everything succeeded and the whole input was consumed.
    bool done() const { return ok_ && pos_ == bytes_.size(); }
    /// Bytes left to read.
    size_t remaining() const { return bytes_.size() - pos_; }

private:
    StringView bytes_;
    Value objects_;
    size_t pos_ = 0;
    bool ok_ = true;
};

/// How a type is encoded. Each specialization provides write(Writer&, const T&),
/// read(Reader&, T&), and schema(), a hash of the type's layout used to reject
/// messages from builds with a different definition. Specialize it to send your own types.
template <class T> struct Codec;

/// Writes v using its Codec.
template <class T> void encode(Writer &w, const T &v) { Codec<T>::write(w, v); }
/// Reads v using its Codec.
template <class T> void decode(Reader &r, T &v) { Codec<T>::read(r, v); }
/// The layout hash of T, computed once.
template <class T> uint32_t schemaOf() {
    static const uint32_t h = Codec<T>::schema();
    return h;
}

/// Booleans as one byte; other numbers as their raw bytes.
template <class T>
    requires(__is_arithmetic(T))
struct Codec<T> {
    static void write(Writer &w, const T &v) {
        if constexpr (is_same_v<T, bool>) w.u8(v ? 1 : 0);
        else w.bytes(&v, sizeof v);
    }
    static void read(Reader &r, T &v) {
        if constexpr (is_same_v<T, bool>) v = r.u8() != 0;
        else r.bytes(&v, sizeof v);
    }
    static uint32_t schema() { return fnv(typeName<T>()); }
};

/// Enums as their underlying integer.
template <class T>
    requires(__is_enum(T))
struct Codec<T> {
    using U = __underlying_type(T);
    static void write(Writer &w, const T &v) { encode(w, static_cast<U>(v)); }
    static void read(Reader &r, T &v) {
        U u{};
        decode(r, u);
        v = static_cast<T>(u);
    }
    static uint32_t schema() { return mix(fnv("enum"), schemaOf<U>()); }
};

/// Strings as a length and the bytes.
template <> struct Codec<String> {
    static void write(Writer &w, const String &v) {
        w.varint(v.size());
        w.bytes(v.data(), v.size());
    }
    static void read(Reader &r, String &v) { v = String(r.view(r.count())); }
    static uint32_t schema() { return fnv("string"); }
};

/// Vectors as a count and the elements.
template <class T> struct Codec<Vector<T>> {
    static void write(Writer &w, const Vector<T> &v) {
        w.varint(v.size());
        for (const T &e : v) encode(w, e);
    }
    static void read(Reader &r, Vector<T> &v) {
        size_t n = r.count();
        v.clear();
        v.reserve(n);
        for (size_t i = 0; i < n && r.ok(); i++) decode(r, v.emplace());
    }
    static uint32_t schema() { return mix(fnv("vector"), schemaOf<T>()); }
};

/// Optionals as a presence byte and, if present, the value.
template <class T> struct Codec<Optional<T>> {
    static void write(Writer &w, const Optional<T> &v) {
        w.u8(v ? 1 : 0);
        if (v) encode(w, *v);
    }
    static void read(Reader &r, Optional<T> &v) {
        v.reset();
        if (!r.u8()) return;
        T e{};
        decode(r, e);
        v = move(e);
    }
    static uint32_t schema() { return mix(fnv("optional"), schemaOf<T>()); }
};

/// Vec3, Quat and Color as their components; Uuid as its 36-character text.
template <> struct Codec<sm::Vec3> {
    static void write(Writer &w, const sm::Vec3 &v) { encode(w, v.x), encode(w, v.y), encode(w, v.z); }
    static void read(Reader &r, sm::Vec3 &v) { decode(r, v.x), decode(r, v.y), decode(r, v.z); }
    static uint32_t schema() { return fnv("vec3"); }
};
template <> struct Codec<sm::Quat> {
    static void write(Writer &w, const sm::Quat &v) { encode(w, v.x), encode(w, v.y), encode(w, v.z), encode(w, v.w); }
    static void read(Reader &r, sm::Quat &v) { decode(r, v.x), decode(r, v.y), decode(r, v.z), decode(r, v.w); }
    static uint32_t schema() { return fnv("quat"); }
};
template <> struct Codec<sm::Color> {
    static void write(Writer &w, const sm::Color &v) { encode(w, v.r), encode(w, v.g), encode(w, v.b), encode(w, v.a); }
    static void read(Reader &r, sm::Color &v) { decode(r, v.r), decode(r, v.g), decode(r, v.b), decode(r, v.a); }
    static uint32_t schema() { return fnv("color"); }
};
template <> struct Codec<sm::Uuid> {
    static void write(Writer &w, const sm::Uuid &v) { w.bytes(v.text, 36); }
    static void read(Reader &r, sm::Uuid &v) {
        r.bytes(v.text, 36);
        v.text[36] = 0;
    }
    static uint32_t schema() { return fnv("uuid"); }
};

/// Game objects (and raw Values) travel beside the bytes and are written as an index.
template <class T>
    requires(is_base_of_v<Object, T>)
struct Codec<T> {
    static void write(Writer &w, const T &v) { w.varint(w.object(v.value())); }
    static void read(Reader &r, T &v) { v = T(r.object()); }
    static uint32_t schema() { return mix(fnv("object"), fnv(typeName<T>())); }
};
template <> struct Codec<Value> {
    static void write(Writer &w, const Value &v) { w.varint(w.object(v)); }
    static void read(Reader &r, Value &v) { v = r.object(); }
    static uint32_t schema() { return fnv("value"); }
};


namespace detail {
/// Converts to any type; used to count an aggregate's fields.
template <class T> struct AnyField {
    template <class U>
        requires(!is_same_v<remove_cvref_t<U>, T>)
    operator U() const;
};
/// True if T can be brace-initialized from as many values as I has.
template <class T, size_t... I> constexpr bool initializableWith(index_sequence<I...>) {
    return requires { T{((void)I, AnyField<T>{})...}; };
}
/// The number of fields of aggregate T (up to 16).
template <class T, size_t N = 0> constexpr size_t fieldCount() {
    if constexpr (N < 16 && initializableWith<T>(make_index_sequence<N + 1>{})) return fieldCount<T, N + 1>();
    else return N;
}

/// Calls visit on each field of aggregate T in order.
template <class T, class F> void forEachField(T &v, F &&visit) {
    constexpr size_t N = fieldCount<remove_cvref_t<T>>();
    if constexpr (N == 0) {
        (void)v, (void)visit;
    } else if constexpr (N == 1) {
        auto &[f0] = v;
        visit(f0);
    } else if constexpr (N == 2) {
        auto &[f0, f1] = v;
        visit(f0), visit(f1);
    } else if constexpr (N == 3) {
        auto &[f0, f1, f2] = v;
        visit(f0), visit(f1), visit(f2);
    } else if constexpr (N == 4) {
        auto &[f0, f1, f2, f3] = v;
        visit(f0), visit(f1), visit(f2), visit(f3);
    } else if constexpr (N == 5) {
        auto &[f0, f1, f2, f3, f4] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4);
    } else if constexpr (N == 6) {
        auto &[f0, f1, f2, f3, f4, f5] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5);
    } else if constexpr (N == 7) {
        auto &[f0, f1, f2, f3, f4, f5, f6] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6);
    } else if constexpr (N == 8) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7);
    } else if constexpr (N == 9) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8);
    } else if constexpr (N == 10) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9);
    } else if constexpr (N == 11) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9), visit(f10);
    } else if constexpr (N == 12) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9), visit(f10), visit(f11);
    } else if constexpr (N == 13) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9), visit(f10), visit(f11), visit(f12);
    } else if constexpr (N == 14) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12, f13] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9), visit(f10), visit(f11), visit(f12), visit(f13);
    } else if constexpr (N == 15) {
        auto &[f0, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12, f13, f14] = v;
        visit(f0), visit(f1), visit(f2), visit(f3), visit(f4), visit(f5), visit(f6), visit(f7), visit(f8), visit(f9), visit(f10), visit(f11), visit(f12), visit(f13), visit(f14);
    }
}
} // namespace detail

/// Plain structs: each field is encoded in declaration order, so no field list is needed.
/// The schema hashes the struct's name and every field's type.
template <class T> struct Codec {
    static_assert(__is_class(T) && __is_aggregate(T),
                  "atl::wire: this type can't be sent. Use a plain struct (public fields, no constructors) of "
                  "supported fields, or specialize atl::wire::Codec<T>");
    static_assert(detail::fieldCount<T>() < 16, "atl::wire: a message struct can have at most 15 fields");

    static void write(Writer &w, const T &v) {
        detail::forEachField(v, [&](const auto &f) { encode(w, f); });
    }
    static void read(Reader &r, T &v) {
        detail::forEachField(v, [&](auto &f) { decode(r, f); });
    }
    static uint32_t schema() {
        uint32_t h = fnv(typeName<T>());
        T sample{};
        detail::forEachField(sample, [&](auto &f) { h = mix(h, schemaOf<remove_cvref_t<decltype(f)>>()); });
        return h;
    }
};


/// A registered message type: its name hash, layout hash and printable name.
struct TypeInfo {
    uint32_t name;
    uint32_t schema;
    StringView display;
};

/// Every message type this module has sent or registered.
inline Vector<const TypeInfo *> &registry() {
    static Vector<const TypeInfo *> list;
    return list;
}
/// The TypeInfo of message type M.
template <class M> const TypeInfo &typeInfo() {
    static const TypeInfo info{fnv(typeName<M>()), schemaOf<M>(), typeName<M>()};
    return info;
}
/// Registers M so a receiver can name it in error messages.
template <class M> inline const bool registered = (registry().push(&typeInfo<M>()), true);

/// The registered type with a name hash, or nullptr.
inline const TypeInfo *findType(uint32_t name) {
    for (const TypeInfo *t : registry())
        if (t->name == name) return t;
    return nullptr;
}

/// Rejects, at compile time, message types that aren't plain structs.
template <class M> constexpr void checkMessage() {
    static_assert(__is_class(M) && __is_aggregate(M) && !is_base_of_v<Object, M>,
                  "a network message is a plain struct (e.g. struct Toggle {}; or struct State { bool on; })");
}

// Network messages must survive the game's network, which cuts strings at their first
// zero byte. COBS (no zero bytes, ~0.4% larger) is the default; -DATL_WIRE_BASE64 sends
// base64 (+33%) instead. Receivers read both. Saved state (pack) always uses base64.
#ifdef ATL_WIRE_BASE64
inline constexpr bool kCobs = false;
#else
inline constexpr bool kCobs = true;
#endif
/// Prefix of a whole message / of one chunk of a split message.
inline constexpr StringView kPrefix = kCobs ? "@atl2:" : "@atl1:";
inline constexpr StringView kChunkPrefix = kCobs ? "@atlc:" : "@atlk:";
/// The method names the SDK receives typed messages under, on the server and client.
inline constexpr const char *kServerInbox = "__atl_sv";
inline constexpr const char *kClientInbox = "__atl_cl";

/// Encoded bytes per packet, keeping each packet under sm::kNetworkPacketLimit once encoded.
inline constexpr size_t kChunkBytes = kCobs ? 60000 : 45000;
/// The largest message that can be sent split into packets (1 MiB).
inline constexpr size_t kMaxMessageBytes = 1 << 20;

namespace detail {
/// Writes to the game log as an error.
inline void logError(StringView message) { atl_raw_error(message.data(), static_cast<int>(message.size())); }
/// Turns bytes into prefix + COBS or base64 text.
inline Value wrap(StringView bytes, StringView prefix, bool cobs = kCobs) {
    Value raw = Value::from(bytes);
    int n = static_cast<int>(prefix.size());
    return Value::adopt(cobs ? atl_raw_cobs_encode(raw.handle(), prefix.data(), n)
                             : atl_raw_base64_encode(raw.handle(), prefix.data(), n));
}
/// Pairs the text with its game objects as {text, object1, ...}, or returns the text alone.
inline Value withObjects(Value text, const Vector<Value> &objects) {
    if (objects.empty()) return text;
    Value t = Value::table();
    t.set(1, text);
    for (size_t i = 0; i < objects.size(); i++) t.set(static_cast<int>(i) + 2, objects[i]);
    return t;
}
/// A new id for a split transfer.
inline uint32_t nextTransferId() {
    static uint32_t id = 0;
    return ++id;
}
} // namespace detail

/// Encodes a message: the type's name hash, its layout hash, then its fields.
template <class M> Writer encodeMessage(const M &msg) {
    checkMessage<M>();
    (void)registered<M>;
    const TypeInfo &type = typeInfo<M>();
    Writer w;
    w.u32(type.name);
    w.u32(type.schema);
    encode(w, msg);
    return w;
}

/// Encoded size of a message in bytes.
template <class M> size_t encodedSize(const M &msg) { return encodeMessage(msg).buffer().size(); }
/// How many packets a message of `encoded` bytes needs.
inline constexpr size_t packetCount(size_t encoded) {
    return encoded <= kChunkBytes ? 1 : (encoded + kChunkBytes - 1) / kChunkBytes;
}
/// How many packets a message needs.
template <class M> size_t packetCount(const M &msg) { return packetCount(encodedSize(msg)); }

/// Encodes a message as one value regardless of size, for storage (which has no packet limit).
template <class M> Value pack(const M &msg) {
    Writer w = encodeMessage(msg);
    return detail::withObjects(detail::wrap(w.buffer().view(), "@atl1:", false), w.objects());
}

/// Encodes a message as one or more network payloads. Messages over kChunkBytes are
/// split into chunks (kChunkPrefix + transfer id, index, count, bytes); the game objects
/// travel with the last chunk. Logs an error and returns nothing above kMaxMessageBytes.
template <class M> Vector<Value> packets(const M &msg, StringView action) {
    Writer w = encodeMessage(msg);
    StringView bytes = w.buffer().view();
    Vector<Value> out;
    if (bytes.size() <= kChunkBytes) {
        out.push(detail::withObjects(detail::wrap(bytes, kPrefix), w.objects()));
        return out;
    }
    if (bytes.size() > kMaxMessageBytes) {
        detail::logError(format("{}: {} is {} bytes encoded, over the {}-byte message limit; not sent", action,
                                typeInfo<M>().display, bytes.size(), kMaxMessageBytes));
        return out;
    }
    uint32_t id = detail::nextTransferId();
    uint32_t count = static_cast<uint32_t>(packetCount(bytes.size()));
    for (uint32_t i = 0; i < count; i++) {
        size_t offset = i * kChunkBytes;
        Writer chunk;
        chunk.u32(id), chunk.u32(i), chunk.u32(count);
        chunk.bytes(bytes.data() + offset, min(kChunkBytes, bytes.size() - offset));
        Value text = detail::wrap(chunk.buffer().view(), kChunkPrefix);
        out.push(i + 1 == count ? detail::withObjects(move(text), w.objects()) : move(text));
    }
    return out;
}

/// What a received payload is.
enum class PacketKind { None, Whole, Chunk };
/// A decoded payload: its kind, its bytes, and the table holding its game objects.
struct Packet {
    PacketKind kind = PacketKind::None;
    String bytes;
    Value objects;
};
/// Recognizes and decodes a payload in any of the supported formats.
inline Packet readPacket(const Value &payload) {
    Packet p;
    bool table = payload.type() == Type::Table;
    Value text = table ? payload[1] : payload;
    struct Format {
        StringView prefix;
        PacketKind kind;
        bool cobs;
    };
    // This build's own format is tried first.
    static constexpr Format formats[] = {
        {"@atl1:", PacketKind::Whole, false}, {"@atlk:", PacketKind::Chunk, false},
        {"@atl2:", PacketKind::Whole, true},  {"@atlc:", PacketKind::Chunk, true},
    };
    for (int i = 0; i < 4; i++) {
        const Format &f = formats[kCobs ? (i + 2) % 4 : i];
        int n = static_cast<int>(f.prefix.size());
        Value bytes = Value::adopt(f.cobs ? atl_raw_cobs_decode(text.handle(), f.prefix.data(), n)
                                          : atl_raw_base64_decode(text.handle(), f.prefix.data(), n));
        if (bytes.isNil()) continue;
        p.kind = f.kind;
        p.bytes = bytes.toString();
        if (table) p.objects = payload;
        break;
    }
    return p;
}

/// Reassembles split messages. Packets from one sender arrive in order, so a new
/// transfer from a sender abandons that sender's unfinished one.
class Assembler {
public:
    /// Outcome of adding a chunk.
    enum class Result { Pending, Complete, Error };

    /// Adds a chunk from `sender`. On Complete, `out` holds the whole message's bytes.
    Result add(const Value &sender, StringView chunk, String &out) {
        Reader r(chunk, Value());
        uint32_t id = r.u32(), index = r.u32(), count = r.u32();
        size_t at = find(sender);
        if (!r.ok() || count < 2 || index >= count || count > packetCount(kMaxMessageBytes)) return drop(at);
        if (index == 0) {
            if (at == kNone) {
                parts_.push({});
                at = parts_.size() - 1;
            }
            parts_[at] = {sender, id, count, 0, String()};
        } else if (at == kNone || parts_[at].id != id || parts_[at].next != index || parts_[at].count != count) {
            return drop(at);
        }
        Partial &part = parts_[at];
        part.bytes.append(r.view(r.remaining()));
        if (++part.next < part.count) return Result::Pending;
        out = move(part.bytes);
        parts_.swapRemove(at);
        return Result::Complete;
    }

private:
    static constexpr size_t kNone = ~size_t(0);
    struct Partial {
        Value sender;
        uint32_t id = 0, count = 0, next = 0;
        String bytes;
    };
    size_t find(const Value &sender) const {
        for (size_t i = 0; i < parts_.size(); i++)
            if (parts_[i].sender == sender) return i;
        return kNone;
    }
    Result drop(size_t at) {
        if (at != kNone) parts_.swapRemove(at);
        return Result::Error;
    }
    Vector<Partial> parts_;
};

/// Why unpackAs failed.
enum class UnpackError { None, NotPacked, OtherType, OtherDefinition, Malformed };
/// Decodes a whole payload as message type M, or none (with the reason in *error).
template <class M> Optional<M> unpackAs(const Value &payload, UnpackError *error = nullptr) {
    auto fail = [&](UnpackError e) -> Optional<M> {
        if (error) *error = e;
        return none;
    };
    Packet p = readPacket(payload);
    if (p.kind != PacketKind::Whole) return fail(UnpackError::NotPacked);
    const TypeInfo &type = typeInfo<M>();
    Reader r(p.bytes.view(), p.objects);
    uint32_t name = r.u32(), schema = r.u32();
    if (name != type.name) return fail(UnpackError::OtherType);
    if (schema != type.schema) return fail(UnpackError::OtherDefinition);
    M msg{};
    decode(r, msg);
    if (!r.done()) return fail(UnpackError::Malformed);
    if (error) *error = UnpackError::None;
    return msg;
}

} // namespace atl::wire
