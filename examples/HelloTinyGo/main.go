package main

import (
	"atl"
	"atl/sm/log"
)

// Mod-wide code: runs once per side as soon as the mod loads, with nothing placed.
// Define only the atl.Mod methods you need.
type HelloMod struct{}

func (HelloMod) ServerOnCreate() { log.Info("Hello TinyGo is running on the server") }
func (HelloMod) ClientOnCreate() { log.Info("Hello TinyGo is running on the client") }

func init() { atl.SetMod(HelloMod{}) }

func main() {}
