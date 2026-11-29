// Freestanding essentials: the small subset of <type_traits> and <utility> the SDK needs.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include <stddef.h>
#include <stdint.h>

// Brace lists ({a, b, c}) need std::initializer_list; without a C++ standard
// library, a layout-compatible one is defined here.
#if __has_include(<initializer_list>)
#include <initializer_list>
#else
namespace std {
template <class E> class initializer_list {
public:
    constexpr initializer_list() noexcept : begin_(nullptr), size_(0) {}
    constexpr size_t size() const noexcept { return size_; }
    constexpr const E *begin() const noexcept { return begin_; }
    constexpr const E *end() const noexcept { return begin_ + size_; }

private:
    constexpr initializer_list(const E *b, size_t n) noexcept : begin_(b), size_(n) {}
    const E *begin_;
    size_t size_;
};
} // namespace std
#endif

namespace atl {

using size_t = ::size_t;

template <class T> struct remove_reference { using type = T; };
template <class T> struct remove_reference<T &> { using type = T; };
template <class T> struct remove_reference<T &&> { using type = T; };
/// Removes a reference from T (std::remove_reference).
template <class T> using remove_reference_t = typename remove_reference<T>::type;

template <class T> struct remove_cv { using type = T; };
template <class T> struct remove_cv<const T> { using type = T; };
template <class T> struct remove_cv<volatile T> { using type = T; };
template <class T> struct remove_cv<const volatile T> { using type = T; };
/// Removes references and const/volatile from T (std::remove_cvref).
template <class T> using remove_cvref_t = typename remove_cv<remove_reference_t<T>>::type;

/// Casts to an rvalue reference so the value can be moved from (std::move).
template <class T> constexpr remove_reference_t<T> &&move(T &&v) noexcept {
    return static_cast<remove_reference_t<T> &&>(v);
}
/// Passes an argument on with its original value category (std::forward).
template <class T> constexpr T &&forward(remove_reference_t<T> &v) noexcept { return static_cast<T &&>(v); }
template <class T> constexpr T &&forward(remove_reference_t<T> &&v) noexcept { return static_cast<T &&>(v); }

/// Exchanges two values by moving (std::swap).
template <class T> void swap(T &a, T &b) noexcept {
    T tmp = move(a);
    a = move(b);
    b = move(tmp);
}

/// True when A and B are the same type (std::is_same_v).
template <class A, class B> inline constexpr bool is_same_v = false;
template <class A> inline constexpr bool is_same_v<A, A> = true;

/// Removes a template from overload resolution unless B is true (std::enable_if).
template <bool B, class T = void> struct enable_if {};
template <class T> struct enable_if<true, T> { using type = T; };
template <bool B, class T = void> using enable_if_t = typename enable_if<B, T>::type;

/// True when Derived is Base or derives from it (std::is_base_of_v).
template <class Base, class Derived> inline constexpr bool is_base_of_v = __is_base_of(Base, Derived);
/// True when T is an enum type (std::is_enum_v).
template <class T> inline constexpr bool is_enum_v = __is_enum(T);

/// A compile-time list of indices, used to expand tuples and struct fields (std::index_sequence).
template <size_t... I> struct index_sequence {};
template <size_t N, size_t... I> struct make_index_sequence_impl : make_index_sequence_impl<N - 1, N - 1, I...> {};
template <size_t... I> struct make_index_sequence_impl<0, I...> { using type = index_sequence<I...>; };
template <size_t N> using make_index_sequence = typename make_index_sequence_impl<N>::type;

/// The smaller of two values.
template <class T> constexpr T min(T a, T b) { return a < b ? a : b; }
/// The larger of two values.
template <class T> constexpr T max(T a, T b) { return a < b ? b : a; }

} // namespace atl

/// Placement new: constructs an object in already-allocated memory.
inline void *operator new(atl::size_t, void *p) noexcept { return p; }
inline void *operator new[](atl::size_t, void *p) noexcept { return p; }
