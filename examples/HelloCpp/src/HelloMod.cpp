#include <atl.hpp>

using namespace sm;

// Mod-wide code: runs once per side as soon as the mod loads, with nothing placed.
class HelloMod : public atl::Mod {
public:
    void server_onCreate() override { log::info("Hello C++ is running on the server"); }
    void client_onCreate() override { log::info("Hello C++ is running on the client"); }
};
ATL_MOD(HelloMod);
