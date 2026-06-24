
#include <iostream>

// We declare a function that does not exist in standard C++ or WASI.
// The Host environment must provide this specific function to us.
extern "C" {
    __attribute__((import_module("host_gui"), import_name("open_window")))
    void host_open_window(int width, int height);
}

int main() {
    std::cout << "[Wasm Guest] Initializing..." << std::endl;

    // The Wasm module asks the Host to open the window
    std::cout << "[Wasm Guest] Requesting host to open an 800x600 window." << std::endl;
    host_open_window(800, 600);

    std::cout << "[Wasm Guest] Execution complete." << std::endl;
    return 0;
}