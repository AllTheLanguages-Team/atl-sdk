package main

import (
	"atl"
	"atl/sm"
	"atl/sm/game"
	"atl/sm/gui"
	"atl/sm/log"
)

// One ShapeClass holds both sides. On a host they share this object, so keep
// fields to one side (readyAt is server-only) or use a split class like Lamp.
//
// Callbacks are found by method name and signature. Only the ones defined exist on
// the game-side class, and one with the wrong signature is silently ignored.
type Jumper struct {
	sm.ShapeClass
	readyAt int
}

func (j *Jumper) ClientCanInteract(sm.Character) bool {
	gui.Interaction("Use", "Jump")
	return true
}

func (j *Jumper) ClientOnInteract(_ sm.Character, pressed bool) {
	if pressed {
		j.Network().SendToServer("sv_jump", nil)
	}
}

// Network targets take the sent data and the sender, converted by type.
func (j *Jumper) SvJump(_ atl.Value, sender sm.Player) {
	now := game.ServerTick()
	if now < j.readyAt {
		return
	}
	j.readyAt = now + 40

	body := j.Shape().Body()
	body.ApplyImpulse(sm.Vec3{Z: body.Mass() * 8}, true, sm.Vec3{})
	log.Info("{} launched {} kg", sender.Name(), body.Mass())
}

func init() {
	// Methods the game calls by name, like SendToServer targets, have to be registered.
	// Fn2 wraps a method taking two arguments.
	sm.Class[Jumper]("Jumper").Method("sv_jump", sm.Fn2((*Jumper).SvJump))
}
