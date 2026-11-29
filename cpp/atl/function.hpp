// atl::Function<R(A...)>: a copyable, type-erased callable (like std::function).
// Copyright (c) 2026 The ATL Team.

#pragma once

#include "memory.hpp"

namespace atl {

/// A copyable wrapper that holds any callable with the signature Sig.
template <class Sig> class Function;

template <class R, class... A> class Function<R(A...)> {
public:
    /// An empty function; calling it is undefined.
    Function() = default;
    /// Wraps any callable (lambda, function pointer, functor).
    template <class F, class = enable_if_t<!is_same_v<remove_cvref_t<F>, Function>>>
    Function(F &&f) : impl_(new Impl<remove_cvref_t<F>>(forward<F>(f))) {}
    Function(const Function &o) : impl_(o.impl_ ? o.impl_->clone() : nullptr) {}
    Function(Function &&o) noexcept : impl_(o.impl_) { o.impl_ = nullptr; }
    ~Function() { delete impl_; }
    Function &operator=(Function o) noexcept {
        swap(impl_, o.impl_);
        return *this;
    }

    /// True when a callable is held.
    explicit operator bool() const { return impl_ != nullptr; }
    /// Calls the held callable.
    R operator()(A... args) const { return impl_->call(forward<A>(args)...); }

private:
    /// Type-erased interface to the held callable.
    struct Base {
        virtual ~Base() = default;
        virtual R call(A... args) = 0;
        virtual Base *clone() const = 0;
    };
    /// Holds a callable of concrete type F.
    template <class F> struct Impl final : Base {
        explicit Impl(F f) : f(move(f)) {}
        R call(A... args) override { return f(forward<A>(args)...); }
        Base *clone() const override { return new Impl(f); }
        F f;
    };
    Base *impl_ = nullptr;
};

} // namespace atl
