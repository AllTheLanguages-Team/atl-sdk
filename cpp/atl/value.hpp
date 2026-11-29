// atl::Value: a handle to a Lua value, and the conversions between C++ and Lua types.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "containers.hpp"
#include "string.hpp"

namespace atl {

/// The Lua type of a Value. Game objects (Shape, Vec3, ...) are Userdata.
enum class Type : int {
    Nil = ATL_TYPE_NIL,
    Boolean = ATL_TYPE_BOOLEAN,
    Number = ATL_TYPE_NUMBER,
    String = ATL_TYPE_STRING,
    Table = ATL_TYPE_TABLE,
    Function = ATL_TYPE_FUNCTION,
    Userdata = ATL_TYPE_USERDATA,
    Thread = ATL_TYPE_THREAD,
};

class Value;
/// Converts between T and Lua. Specialize it to pass your own types to and from Lua:
/// provide `static detail::Arg toArg(const T &)` and/or `static T from(const Value &)`.
template <class T, class Enable = void> struct Convert;

namespace detail {

/// One argument of a pending call, converted without creating a handle
/// where possible (numbers, booleans and strings go straight to the host).
struct Arg {
    enum Kind : uint8_t { Nil, Number, Boolean, Str, Handle } kind = Nil;
    double number = 0;
    StringView str;
    atl_value handle = 0;
    atl_value owned = 0;

    Arg() = default;
    Arg(const Arg &) = delete;
    Arg(Arg &&o) noexcept : kind(o.kind), number(o.number), str(o.str), handle(o.handle), owned(o.owned) { o.owned = 0; }
    ~Arg() {
        if (owned) atl_free(owned);
    }

    /// Appends this argument to the host's argument buffer.
    void push() const {
        switch (kind) {
        case Nil: atl_arg_nil(); break;
        case Number: atl_arg_number(number); break;
        case Boolean: atl_arg_bool(number != 0); break;
        case Str: atl_raw_arg_string(str.data(), static_cast<int>(str.size())); break;
        case Handle: atl_arg(handle); break;
        }
    }
};

/// Builders for each kind of argument. An owned handle is freed with the Arg.
inline Arg numberArg(double x) {
    Arg a;
    a.kind = Arg::Number;
    a.number = x;
    return a;
}
inline Arg boolArg(bool b) {
    Arg a;
    a.kind = Arg::Boolean;
    a.number = b ? 1 : 0;
    return a;
}
inline Arg stringArg(StringView s) {
    Arg a;
    a.kind = Arg::Str;
    a.str = s;
    return a;
}
inline Arg handleArg(atl_value h) {
    Arg a;
    a.kind = h ? Arg::Handle : Arg::Nil;
    a.handle = h;
    return a;
}
inline Arg ownedArg(atl_value h) {
    Arg a = handleArg(h);
    a.owned = h;
    return a;
}

/// Traps the mod with `context` and the host's last error message.
[[noreturn]] inline void luaError(StringView context) {
    char buf[512];
    int n = atl_last_error(buf, sizeof buf);
    String msg = String(context) + ": " + StringView(buf, n < int(sizeof buf) ? n : int(sizeof buf));
    atl_raw_abort(msg.data(), static_cast<int>(msg.size()));
    __builtin_unreachable();
}

/// Converts a C++ value to an Arg via Convert.
template <class T> Arg toArg(const T &v) { return Convert<remove_cvref_t<T>>::toArg(v); }

/// Calls fn(args...) on the host; returns the result count, or -1 on a Lua error.
template <class... A> int invoke(atl_value fn, const A &...args) {
    Arg prepared[sizeof...(A) + 1] = {toArg(args)...};
    atl_begin();
    for (size_t i = 0; i < sizeof...(A); i++) prepared[i].push();
    return atl_call(fn);
}
/// Calls obj:name(args...) on the host; returns the result count, or -1 on a Lua error.
template <class... A> int invokeMethod(atl_value obj, StringView name, const A &...args) {
    Arg prepared[sizeof...(A) + 1] = {toArg(args)...};
    atl_begin();
    for (size_t i = 0; i < sizeof...(A); i++) prepared[i].push();
    return atl_raw_call_method(obj, name.data(), static_cast<int>(name.size()));
}

/// Reads the first result of the last call as R (nil/0 when there was none).
template <class R> R firstResult(int n);

}

/// A handle to any Lua value: tables, functions, game objects, strings...
/// The handle is freed when the Value is destroyed; copies get their own handle.
class Value {
public:
    /// Nil.
    Value() = default;
    Value(const Value &o) : h_(o.h_ ? atl_dup(o.h_) : 0) {}
    Value(Value &&o) noexcept : h_(o.h_), owned_(o.owned_) { o.h_ = 0; }
    ~Value() {
        if (owned_ && h_) atl_free(h_);
    }
    Value &operator=(Value o) noexcept {
        swap(h_, o.h_);
        swap(owned_, o.owned_);
        return *this;
    }
    /// Takes ownership of a raw handle.
    static Value adopt(atl_value h) {
        Value v;
        v.h_ = h;
        return v;
    }
    /// Wraps a raw handle without taking ownership; it isn't freed.
    static Value borrow(atl_value h) {
        Value v;
        v.h_ = h;
        v.owned_ = false;
        return v;
    }
    /// Gives up ownership and returns a raw handle the caller must free.
    atl_value release() {
        atl_value h = h_;
        if (!owned_) h = h ? atl_dup(h) : 0;
        h_ = 0;
        return h;
    }
    /// Looks up a dotted global path, e.g. Value::global("sm.vec3.new").
    static Value global(StringView path) { return adopt(atl_raw_global(path.data(), static_cast<int>(path.size()))); }
    /// A new empty table.
    static Value table() { return adopt(atl_table()); }
    /// Converts a C++ value to Lua.
    template <class T> static Value from(const T &v);

    /// The raw handle.
    atl_value handle() const { return h_; }
    /// True for nil.
    bool isNil() const { return h_ == 0; }
    /// True for anything but nil.
    explicit operator bool() const { return h_ != 0; }
    /// The Lua type.
    Type type() const { return static_cast<Type>(atl_type(h_)); }
    /// True when the type is t.
    bool is(Type t) const { return type() == t; }
    /// Lua truthiness: false only for nil and false.
    bool truthy() const { return h_ && atl_to_bool(h_); }
    /// The value as a number (0 if it isn't one).
    double toNumber() const { return atl_to_number(h_); }
    /// Lua's tostring() of the value.
    String toString() const {
        char buf[256];
        int n = atl_to_string(h_, buf, sizeof buf);
        if (n <= int(sizeof buf)) return String(buf, n);
        String s;
        s.reserve(n);
        char *big = static_cast<char *>(malloc(n));
        atl_to_string(h_, big, n);
        s.append(StringView(big, n));
        free(big);
        return s;
    }
    /// Converts the value to T.
    template <class T> T as() const { return Convert<T>::from(*this); }

    /// t[field].
    Value operator[](StringView field) const {
        return adopt(atl_raw_get_field(h_, field.data(), static_cast<int>(field.size())));
    }
    /// t[index]. Lua indices start at 1.
    Value operator[](int index) const { return adopt(atl_get_index(h_, index)); }
    /// t[key] with any key.
    Value get(const Value &key) const { return adopt(atl_get(h_, key.h_)); }
    /// t[field] converted to T.
    template <class T> T get(StringView field) const { return (*this)[field].template as<T>(); }
    /// t[field] as a number, without creating a handle.
    double number(StringView field) const {
        return atl_raw_get_number(h_, field.data(), static_cast<int>(field.size()));
    }
    /// t[field] = v. Returns *this for chaining.
    template <class T> Value &set(StringView field, const T &v) {
        Value val = Value::from(v);
        atl_raw_set_field(h_, field.data(), static_cast<int>(field.size()), val.h_);
        return *this;
    }
    /// t[index] = v. Returns *this for chaining.
    template <class T> Value &set(int index, const T &v) {
        Value val = Value::from(v);
        atl_set_index(h_, index, val.h_);
        return *this;
    }
    /// The length operator #t.
    int length() const { return atl_len(h_); }
    /// Appends v at t[#t + 1].
    template <class T> Value &append(const T &v) { return set(length() + 1, v); }
    /// Iterates the table's key/value pairs: `for (auto &[k, v] : t.pairs())`.
    class PairRange pairs() const;
    /// Calls the value as a function and returns its first result as R.
    /// A Lua error traps the mod.
    template <class R = Value, class... A> R call(const A &...args) const {
        int n = detail::invoke(h_, args...);
        if (n < 0) detail::luaError("atl: call failed");
        return detail::firstResult<R>(n);
    }
    /// Calls value:name(args...) and returns its first result as R.
    /// A Lua error traps the mod.
    template <class R = Value, class... A> R method(StringView name, const A &...args) const {
        int n = detail::invokeMethod(h_, name, args...);
        if (n < 0) detail::luaError(String(":") + name);
        return detail::firstResult<R>(n);
    }
    /// Calls the value as a function and returns every result, or none if it
    /// raised an error, so the mod can handle the failure itself.
    template <class... A> Optional<Vector<Value>> tryCall(const A &...args) const {
        int n = detail::invoke(h_, args...);
        if (n < 0) return none;
        Vector<Value> out;
        for (int i = 0; i < n; i++) out.push(adopt(atl_result(i)));
        return out;
    }
    /// Calls value:name(args...) and returns every result.
    template <class... A> Vector<Value> methodAll(StringView name, const A &...args) const {
        int n = detail::invokeMethod(h_, name, args...);
        if (n < 0) detail::luaError(String(":") + name);
        Vector<Value> out;
        for (int i = 0; i < n; i++) out.push(adopt(atl_result(i)));
        return out;
    }
    /// Calls the value as a function and returns every result.
    template <class... A> Vector<Value> callAll(const A &...args) const {
        int n = detail::invoke(h_, args...);
        if (n < 0) detail::luaError("atl: call failed");
        Vector<Value> out;
        for (int i = 0; i < n; i++) out.push(adopt(atl_result(i)));
        return out;
    }

    /// Lua equality (==).
    friend bool operator==(const Value &a, const Value &b) { return atl_equals(a.h_, b.h_) != 0; }

private:
    atl_value h_ = 0;
    bool owned_ = true;
};

/// Lua's tostring() of v, for format().
inline String toString(const Value &v) { return v.toString(); }

/// One key/value pair produced by pairs().
struct Pair {
    Value key, value;
};

/// Iterator over a table with Lua's next(); used by Value::pairs().
class PairIterator {
public:
    PairIterator(const Value *t, Value key) : t_(t), key_(move(key)) { load(); }
    bool operator!=(const PairIterator &) const { return !key_.isNil(); }
    void operator++() {
        key_ = Value::adopt(atl_next(t_->handle(), key_.handle()));
        load();
    }
    const Pair &operator*() const { return pair_; }

private:
    void load() {
        if (!key_.isNil()) pair_ = {key_, t_->get(key_)};
    }
    const Value *t_;
    Value key_;
    Pair pair_;
};

/// The range returned by Value::pairs().
class PairRange {
public:
    explicit PairRange(const Value *t) : t_(t) {}
    PairIterator begin() const { return PairIterator(t_, Value::adopt(atl_next(t_->handle(), 0))); }
    PairIterator end() const { return PairIterator(t_, Value()); }

private:
    const Value *t_;
};

inline PairRange Value::pairs() const { return PairRange(this); }

/// Converts to Lua nil; pass `atl::nil` as an argument.
struct Nil {};
inline constexpr Nil nil{};
/// Built-in Lua conversions: Value, nil, bool, numbers, enums (as numbers),
/// strings, Optional<T> (nil when empty) and Vector<T> (a 1-based array table).
template <> struct Convert<Value> {
    static detail::Arg toArg(const Value &v) { return detail::handleArg(v.handle()); }
    static Value from(const Value &v) { return v; }
};
template <> struct Convert<Nil> {
    static detail::Arg toArg(const Nil &) { return detail::Arg(); }
};
template <> struct Convert<bool> {
    static detail::Arg toArg(bool b) { return detail::boolArg(b); }
    static bool from(const Value &v) { return v.truthy(); }
};

/// True for the arithmetic types that convert to and from Lua numbers.
template <class T> inline constexpr bool is_number_v =
    is_same_v<T, double> || is_same_v<T, float> || is_same_v<T, int> || is_same_v<T, unsigned> ||
    is_same_v<T, long> || is_same_v<T, unsigned long> || is_same_v<T, long long> || is_same_v<T, int64_t> ||
    is_same_v<T, uint64_t> || is_same_v<T, int16_t> || is_same_v<T, uint16_t> || is_same_v<T, int8_t> ||
    is_same_v<T, uint8_t>;

template <class T> struct Convert<T, enable_if_t<is_number_v<T>>> {
    static detail::Arg toArg(T x) { return detail::numberArg(static_cast<double>(x)); }
    static T from(const Value &v) { return static_cast<T>(v.toNumber()); }
};
template <class T> struct Convert<T, enable_if_t<is_enum_v<T>>> {
    static detail::Arg toArg(T x) { return detail::numberArg(static_cast<double>(static_cast<long long>(x))); }
    static T from(const Value &v) { return static_cast<T>(static_cast<long long>(v.toNumber())); }
};

template <> struct Convert<StringView> {
    static detail::Arg toArg(StringView s) { return detail::stringArg(s); }
};
template <> struct Convert<String> {
    static detail::Arg toArg(const String &s) { return detail::stringArg(s.view()); }
    static String from(const Value &v) { return v.isNil() ? String() : v.toString(); }
};
template <size_t N> struct Convert<char[N]> {
    static detail::Arg toArg(const char (&s)[N]) { return detail::stringArg(StringView(s, N - 1)); }
};
template <> struct Convert<const char *> {
    static detail::Arg toArg(const char *s) { return detail::stringArg(StringView(s)); }
};
template <class T> struct Convert<Optional<T>> {
    static detail::Arg toArg(const Optional<T> &o) { return o ? detail::toArg(*o) : detail::Arg(); }
    static Optional<T> from(const Value &v) {
        if (v.isNil()) return none;
        return Convert<T>::from(v);
    }
};
template <class T> struct Convert<Vector<T>> {
    static detail::Arg toArg(const Vector<T> &vec) {
        Value t = Value::table();
        for (size_t i = 0; i < vec.size(); i++) t.set(static_cast<int>(i + 1), vec[i]);
        return detail::ownedArg(t.release());
    }
    static Vector<T> from(const Value &v) {
        Vector<T> out;
        if (!v.is(Type::Table)) return out;
        int n = v.length();
        out.reserve(n);
        for (int i = 1; i <= n; i++) out.push(Convert<T>::from(v[i]));
        return out;
    }
};

template <class T> Value Value::from(const T &v) {
    if constexpr (is_same_v<T, Value>) {
        return v;
    } else {
        detail::Arg a = detail::toArg(v);
        switch (a.kind) {
        case detail::Arg::Nil: return Value();
        case detail::Arg::Number: return adopt(atl_number(a.number));
        case detail::Arg::Boolean: return adopt(atl_bool(a.number != 0));
        case detail::Arg::Str: return adopt(atl_raw_string(a.str.data(), static_cast<int>(a.str.size())));
        case detail::Arg::Handle:
            if (a.owned) {
                atl_value h = a.owned;
                a.owned = 0;
                return adopt(h);
            }
            return adopt(atl_dup(a.handle));
        }
        return Value();
    }
}

namespace detail {
/// Reads the first result as R. Numbers skip creating a handle.
template <class R> R firstResult(int n) {
    if constexpr (is_same_v<R, void>) {
        (void)n;
    } else if constexpr (is_number_v<R>) {
        return n > 0 ? static_cast<R>(atl_result_number(0)) : R();
    } else {
        return Convert<R>::from(n > 0 ? Value::adopt(atl_result(0)) : Value());
    }
}
} // namespace detail
/// Base class for game object wrappers (Shape, Body, Player, ...). Holds the
/// Lua object and calls its methods.
class Object {
public:
    /// A null object.
    Object() = default;
    /// Wraps a Lua object.
    explicit Object(Value v) : v_(move(v)) {}

    /// The wrapped Lua value.
    const Value &value() const { return v_; }
    /// True when the wrapper holds an object (it may still have been destroyed).
    explicit operator bool() const { return !v_.isNil(); }
    /// True when the object still exists in the game (sm.exists).
    bool exists() const {
        static Value fn = Value::global("sm.exists");
        return !v_.isNil() && fn.call<bool>(v_);
    }
    /// Same object.
    friend bool operator==(const Object &a, const Object &b) { return a.v_ == b.v_; }
    /// tostring() of the Lua object.
    friend String toString(const Object &o) { return o.v_.toString(); }

protected:
    /// Calls the Lua method `name` on the object.
    template <class R = void, class... A> R call(StringView name, const A &...args) const {
        return v_.method<R>(name, args...);
    }

    Value v_;
};

template <class T> struct Convert<T, enable_if_t<is_base_of_v<Object, T>>> {
    static detail::Arg toArg(const T &o) { return detail::handleArg(o.value().handle()); }
    static T from(const Value &v) { return T(v); }
};
/// Declares the constructors every Object subclass needs.
#define ATL_OBJECT(T)                                                                                                  \
    T() = default;                                                                                                     \
    explicit T(::atl::Value v) : ::atl::Object(::atl::move(v)) {}
/// A Value for a global path, looked up once and cached,
/// e.g. ATL_GLOBAL("sm.game.getDifficulty").call<int>().
#define ATL_GLOBAL(path)                                                                                               \
    (static_cast<const ::atl::Value &>([]() -> const ::atl::Value & {                                                  \
        static ::atl::Value cached = ::atl::Value::global(path);                                                       \
        return cached;                                                                                                 \
    }()))

} // namespace atl
