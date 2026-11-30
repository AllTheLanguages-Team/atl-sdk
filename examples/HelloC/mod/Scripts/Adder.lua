-- Loads the ATL loader (the mod depends on it) so sm.allthelanguages exists.
dofile("$CONTENT_b6e3437f-3460-4ec3-ade6-5e12e20765c5/Scripts/AllTheLanguages/Init.lua")

Adder = class()

function Adder:client_canInteract()
    sm.gui.setInteractionText("", sm.gui.getKeyBinding("Use", true), "Ask C for 2 + 3")
    return true
end

function Adder:client_onInteract(character, pressed)
    if not pressed then return end

    -- The id comes from Scripts/hello.json.
    local hello = sm.allthelanguages.getMod("example.hello-c")
    if hello then
        sm.gui.chatMessage("C says 2 + 3 = " .. hello:call("add", 2, 3))
    end
end
