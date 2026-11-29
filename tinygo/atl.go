// AllTheLanguages TinyGo SDK: import atl and atl/sm (and the atl/sm/... packages you use)
// to get the whole sm API.
// Copyright (c) 2026 The ATL Team.

package atl

type SdkVersion struct {
	Major int32
	Minor int32
	Micro int32
}

var SDK_VERSION = SdkVersion{
	Major: 1,
	Minor: 0,
	Micro: 0,
}
