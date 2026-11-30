package main

import (
	"atl/sm"
	"atl/sm/gui"
)

// The messages the Lamp's halves exchange, encoded by field position. Changing
// LampState makes old saves unreadable: LoadState() then returns false.
type Toggle struct{}

type LampState struct {
	On bool
	By string
}

// A split class: this half only exists on the server, so its callbacks drop
// the Server prefix (OnCreate is server_onCreate).
type LampServer struct {
	sm.ServerShapeClass
	state LampState
}

func (l *LampServer) OnCreate() {
	l.LoadState(&l.state)
	l.apply()
}

func (l *LampServer) OnToggle(_ Toggle, sender sm.Player) {
	l.state = LampState{On: !l.state.On, By: sender.Name()}
	l.apply()
	l.SaveState(l.state)
}

func (l *LampServer) apply() {
	color := sm.ColorRGB(0x555555)
	if l.state.On {
		color = sm.ColorRGB(0xffd23f)
	}
	l.Interactable().SetActive(l.state.On)
	l.Shape().SetColor(color)
	// Typed SetClientData: the latest value is kept and sent to players who join later.
	l.Network().Sync(l.state, 1)
}

// A separate object from the server half even on a host, so state here is
// always a copy of what the server synced.
type LampClient struct {
	sm.ClientShapeClass
	state LampState
}

func (l *LampClient) CanInteract(sm.Character) bool {
	label := "Turn on"
	if l.state.On {
		label = "Turn off"
	}
	if l.state.By != "" {
		label += " (last: " + l.state.By + ")"
	}
	gui.Interaction("Use", label)
	return true
}

func (l *LampClient) OnInteract(_ sm.Character, pressed bool) {
	if pressed {
		l.Network().Send(Toggle{})
	}
}

func (l *LampClient) OnState(s LampState) { l.state = s }

func init() {
	// Both halves register under "Lamp", the shapeset's classname. HandleFrom also
	// passes the sending player, which only the server half can ask for.
	sm.ServerClass[LampServer]("Lamp").On(sm.HandleFrom((*LampServer).OnToggle))
	sm.ClientClass[LampClient]("Lamp").On(sm.Handle((*LampClient).OnState))
}
