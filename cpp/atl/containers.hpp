// Vector<T> and Optional<T>: the parts of std::vector and std::optional the SDK needs.
// Copyright (c) 2026 The ATL Team.

#pragma once

#include "memory.hpp"

namespace atl {

/// A growable array (like std::vector).
template <class T> class Vector {
public:
    /// An empty vector.
    Vector() = default;
    /// A vector holding the listed items.
    Vector(std::initializer_list<T> items) {
        reserve(items.size());
        for (const T &v : items) push(v);
    }
    Vector(const Vector &o) {
        reserve(o.size_);
        for (const T &v : o) push(v);
    }
    Vector(Vector &&o) noexcept : data_(o.data_), size_(o.size_), cap_(o.cap_) { o.data_ = nullptr, o.size_ = o.cap_ = 0; }
    ~Vector() {
        clear();
        free(data_);
    }
    Vector &operator=(Vector o) noexcept {
        swap(data_, o.data_);
        swap(size_, o.size_);
        swap(cap_, o.cap_);
        return *this;
    }

    /// Number of elements.
    size_t size() const { return size_; }
    /// True when there are no elements.
    bool empty() const { return size_ == 0; }
    /// The element at index i (unchecked).
    T &operator[](size_t i) { return data_[i]; }
    const T &operator[](size_t i) const { return data_[i]; }
    /// Iteration over the elements.
    T *begin() { return data_; }
    T *end() { return data_ + size_; }
    const T *begin() const { return data_; }
    const T *end() const { return data_ + size_; }
    /// The last element. The vector must not be empty.
    T &back() { return data_[size_ - 1]; }

    /// Makes room for at least n elements without reallocating.
    void reserve(size_t n) {
        if (n <= cap_) return;
        T *next = static_cast<T *>(malloc(n * sizeof(T)));
        for (size_t i = 0; i < size_; i++) {
            new (next + i) T(move(data_[i]));
            data_[i].~T();
        }
        free(data_);
        data_ = next;
        cap_ = n;
    }
    /// Constructs a new element at the end from args and returns it.
    template <class... A> T &emplace(A &&...args) {
        if (size_ == cap_) reserve(cap_ ? cap_ * 2 : 4);
        return *new (data_ + size_++) T(forward<A>(args)...);
    }
    /// Appends a copy or moved value.
    void push(const T &v) { emplace(v); }
    void push(T &&v) { emplace(move(v)); }
    /// Removes the last element. The vector must not be empty.
    void pop() { data_[--size_].~T(); }
    /// Removes every element, keeping the capacity.
    void clear() {
        while (size_) pop();
    }
    /// Removes element i in O(1) by moving the last element into its place.
    /// Changes the order of the remaining elements.
    void swapRemove(size_t i) {
        if (i + 1 != size_) data_[i] = move(data_[size_ - 1]);
        pop();
    }

private:
    T *data_ = nullptr;
    size_t size_ = 0;
    size_t cap_ = 0;
};

/// Tag type for an empty Optional.
struct NullOpt {};
/// Pass or return `none` for "no value".
inline constexpr NullOpt none{};

/// Either holds a T or holds nothing (like std::optional).
template <class T> class Optional {
public:
    /// Empty.
    Optional() = default;
    Optional(NullOpt) {}
    /// Holds a copy or moved value.
    Optional(const T &v) : has_(true) { new (storage_) T(v); }
    Optional(T &&v) : has_(true) { new (storage_) T(move(v)); }
    Optional(const Optional &o) : has_(o.has_) {
        if (has_) new (storage_) T(*o);
    }
    Optional(Optional &&o) noexcept : has_(o.has_) {
        if (has_) new (storage_) T(move(*o));
    }
    ~Optional() { reset(); }
    Optional &operator=(Optional o) {
        reset();
        if (o.has_) {
            new (storage_) T(move(*o));
            has_ = true;
        }
        return *this;
    }

    /// True when a value is held.
    explicit operator bool() const { return has_; }
    /// Same as operator bool.
    bool hasValue() const { return has_; }
    /// The held value. The Optional must not be empty.
    T &operator*() { return *reinterpret_cast<T *>(storage_); }
    const T &operator*() const { return *reinterpret_cast<const T *>(storage_); }
    T *operator->() { return &**this; }
    const T *operator->() const { return &**this; }
    /// The held value, or fallback when empty.
    T valueOr(T fallback) const { return has_ ? **this : fallback; }

    /// Destroys the held value, leaving the Optional empty.
    void reset() {
        if (has_) (**this).~T();
        has_ = false;
    }

private:
    alignas(T) unsigned char storage_[sizeof(T)];
    bool has_ = false;
};

} // namespace atl
