// Builder guides (sm.builderGuide; see sm.BuilderGuide).
// Copyright (c) 2026 The ATL Team.

package builderguides

import (
	"atl"
	"atl/sm"
)

// Creates a guide that checks a creation against a blueprint.
//
// Parameters:
//   - blueprintPath: the blueprint file's path.
//   - root: the shape the creation is built from.
//   - ignoreBlockUuid: true to accept any block type where the blueprint has blocks.
//   - recordErrors: true to count mismatches for ErrorInfo().
//   - allowExtraBlocks: true to allow blocks the blueprint doesn't have.
//
// Returns: the guide.
func Create(blueprintPath string, root sm.Shape, ignoreBlockUuid, recordErrors, allowExtraBlocks bool) sm.BuilderGuide {
	return atl.CallAs[sm.BuilderGuide](atl.Cached("sm.builderGuide.createBuilderGuide"), blueprintPath, root,
		ignoreBlockUuid, recordErrors, allowExtraBlocks)
}
