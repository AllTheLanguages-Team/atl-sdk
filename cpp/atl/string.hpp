// StringView, String, toString and format.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "memory.hpp"

namespace atl {

/// A non-owning view of a run of characters (like std::string_view).
class StringView {
public:
    /// An empty view.
    constexpr StringView() = default;
    /// A view of `size` bytes at `data`.
    constexpr StringView(const char *data, size_t size) : data_(data), size_(size) {}
    /// A view of a zero-terminated string.
    constexpr StringView(const char *cstr) : data_(cstr), size_(cstr ? __builtin_strlen(cstr) : 0) {}

    /// Pointer to the first character (not zero-terminated in general).
    constexpr const char *data() const { return data_; }
    /// Number of characters.
    constexpr size_t size() const { return size_; }
    /// True when there are no characters.
    constexpr bool empty() const { return size_ == 0; }
    /// The character at index i (unchecked).
    constexpr char operator[](size_t i) const { return data_[i]; }
    /// Iteration over the characters.
    constexpr const char *begin() const { return data_; }
    constexpr const char *end() const { return data_ + size_; }

    /// Up to n characters starting at pos; pos past the end gives an empty view.
    constexpr StringView substr(size_t pos, size_t n = size_t(-1)) const {
        if (pos > size_) pos = size_;
        return {data_ + pos, min(n, size_ - pos)};
    }
    /// True when the view begins with p.
    constexpr bool startsWith(StringView p) const { return size_ >= p.size_ && substr(0, p.size_) == p; }
    /// True when the view ends with s.
    constexpr bool endsWith(StringView s) const { return size_ >= s.size_ && substr(size_ - s.size_) == s; }
    /// Index of the first c at or after `from`, or npos.
    constexpr size_t find(char c, size_t from = 0) const {
        for (size_t i = from; i < size_; i++)
            if (data_[i] == c) return i;
        return npos;
    }

    /// Compares contents.
    friend constexpr bool operator==(StringView a, StringView b) {
        if (a.size_ != b.size_) return false;
        size_t i = 0;
        if (!__builtin_is_constant_evaluated()) {
            // Compare a word at a time: the VM loads words natively but interprets each loop iteration.
            for (; i + 4 <= a.size_; i += 4) {
                uint32_t x, y;
                __builtin_memcpy(&x, a.data_ + i, 4);
                __builtin_memcpy(&y, b.data_ + i, 4);
                if (x != y) return false;
            }
        }
        for (; i < a.size_; i++)
            if (a.data_[i] != b.data_[i]) return false;
        return true;
    }

    /// Returned by find when nothing matches.
    static constexpr size_t npos = size_t(-1);

private:
    const char *data_ = "";
    size_t size_ = 0;
};

/// An owning, growable, zero-terminated string.
class String {
public:
    /// An empty string.
    String() = default;
    /// Copies from a view, a C string, or a pointer and length.
    String(StringView v) { append(v); }
    String(const char *cstr) : String(StringView(cstr)) {}
    String(const char *data, size_t size) : String(StringView(data, size)) {}
    String(const String &o) : String(o.view()) {}
    String(String &&o) noexcept : data_(o.data_), size_(o.size_), cap_(o.cap_) { o.data_ = nullptr, o.size_ = o.cap_ = 0; }
    ~String() { free(data_); }

    /// Assignment copies or moves the contents.
    String &operator=(const String &o) {
        if (this != &o) {
            size_ = 0;
            append(o.view());
        }
        return *this;
    }
    String &operator=(String &&o) noexcept {
        swap(data_, o.data_);
        swap(size_, o.size_);
        swap(cap_, o.cap_);
        return *this;
    }

    /// The characters, always zero-terminated ("" when empty).
    const char *data() const { return data_ ? data_ : ""; }
    /// Same as data().
    const char *c_str() const { return data(); }
    /// Number of characters, not counting the terminator.
    size_t size() const { return size_; }
    /// True when the string has no characters.
    bool empty() const { return size_ == 0; }
    /// The character at index i (unchecked).
    char operator[](size_t i) const { return data_[i]; }
    char &operator[](size_t i) { return data_[i]; }
    /// A view of the whole string.
    StringView view() const { return {data(), size_}; }
    operator StringView() const { return view(); }

    /// Makes room for at least n characters without reallocating.
    void reserve(size_t n) {
        if (n + 1 <= cap_) return;
        size_t cap = max(n + 1, cap_ * 2);
        data_ = static_cast<char *>(realloc(data_, cap));
        cap_ = cap;
    }
    /// Appends characters to the end.
    String &append(StringView v) {
        reserve(size_ + v.size());
        memcpy(data_ + size_, v.data(), v.size());
        size_ += v.size();
        data_[size_] = 0;
        return *this;
    }
    String &append(char c) { return append(StringView(&c, 1)); }
    String &operator+=(StringView v) { return append(v); }
    String &operator+=(char c) { return append(c); }
    /// Empties the string, keeping its capacity.
    void clear() {
        size_ = 0;
        if (data_) data_[0] = 0;
    }

    /// Concatenates two strings.
    friend String operator+(StringView a, StringView b) {
        String s;
        s.reserve(a.size() + b.size());
        return move(s.append(a).append(b));
    }
    /// Compares contents. One overload per right-hand type keeps C++20's
    /// reversed-operator rewriting unambiguous.
    friend bool operator==(const String &a, const String &b) { return a.view() == b.view(); }
    friend bool operator==(const String &a, StringView b) { return a.view() == b; }
    friend bool operator==(const String &a, const char *b) { return a.view() == StringView(b); }

private:
    char *data_ = nullptr;
    size_t size_ = 0;
    size_t cap_ = 0;
};

// toString overloads turn a value into text for format() and the logging functions.
// Add an overload for your own type to make it formattable.
///
inline String toString(StringView v) { return String(v); }
inline String toString(const String &s) { return s; }
inline String toString(const char *s) { return String(s); }
inline String toString(bool b) { return String(b ? "true" : "false"); }
inline String toString(char c) { return String(&c, 1); }

/// Integers in decimal.
inline String toString(long long v) {
    char buf[24];
    int i = sizeof buf;
    bool neg = v < 0;
    unsigned long long u = neg ? 0ull - static_cast<unsigned long long>(v) : static_cast<unsigned long long>(v);
    do {
        buf[--i] = static_cast<char>('0' + u % 10);
        u /= 10;
    } while (u);
    if (neg) buf[--i] = '-';
    return String(buf + i, sizeof buf - i);
}
inline String toString(int v) { return toString(static_cast<long long>(v)); }
inline String toString(long v) { return toString(static_cast<long long>(v)); }
inline String toString(unsigned v) { return toString(static_cast<long long>(v)); }
inline String toString(unsigned long v) { return toString(static_cast<long long>(v)); }

/// Doubles: whole numbers print without a fraction, anything else through
/// Lua's tostring, so the output matches what a Lua mod would print.
inline String toString(double v) {
    if (v == static_cast<double>(static_cast<long long>(v)) && v < 1e15 && v > -1e15)
        return toString(static_cast<long long>(v));
    atl_value h = atl_number(v);
    char buf[64];
    int n = atl_to_string(h, buf, sizeof buf);
    atl_free(h);
    return String(buf, n < int(sizeof buf) ? n : int(sizeof buf));
}
/// Floats print like doubles.
inline String toString(float v) { return toString(static_cast<double>(v)); }

namespace detail {
/// Appends the rest of the format string once all arguments are used.
inline void formatInto(String &out, StringView fmt) { out += fmt; }

/// Replaces the first "{}" in fmt with toString(first) and continues with
/// the remaining arguments. Arguments beyond the last "{}" are ignored.
template <class T, class... Rest>
void formatInto(String &out, StringView fmt, const T &first, const Rest &...rest) {
    for (size_t i = 0; i + 1 < fmt.size(); i++) {
        if (fmt[i] == '{' && fmt[i + 1] == '}') {
            out += fmt.substr(0, i);
            out += toString(first);
            formatInto(out, fmt.substr(i + 2), rest...);
            return;
        }
    }
    out += fmt;
}
} // namespace detail

/// Builds a string by replacing each "{}" in fmt with the next argument's
/// toString(), e.g. atl::format("pos {} speed {}", pos, 12.5).
template <class... Args> String format(StringView fmt, const Args &...args) {
    String out;
    detail::formatInto(out, fmt, args...);
    return out;
}

} // namespace atl
