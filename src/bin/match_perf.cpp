#include <string>
#include <zlib.h> // falls zlib verfügbar ist

#include <chrono>
#include <cstdint>
#include <iostream>
#include <random>
#include <variant>
#include <optional>

template <class... Ts>
struct overloaded : Ts... {
    using Ts::operator()...;
};

template <class... Ts> overloaded(Ts...) -> overloaded<Ts...>;


struct Ping {
  uint64_t seq;
  unsigned char priority;
};
struct DataChunk {
  uint32_t  id;
  std::optional<std::string> payload;
  unsigned char priority;
};

struct Resize {
  uint32_t width;
  uint32_t height;  
};
struct Shutdown {
  std::optional<std::string> reason;
};

    
using Event = std::variant<Ping, DataChunk, Resize, Shutdown>;


uint64_t process_event(Event& event) {
  return std::visit(overloaded{
      [](Ping &p) { return 0; },
      [](DataChunk &d) { return 0; },
      [](Resize &r) {return 0;},
      [](Shutdown& s){return 0;},      
        }, event);
}


std::uint64_t consume_string(std::string s) {
    uLong crc = ::crc32(0L, Z_NULL, 0);
    if (!s.empty()) {
        crc = ::crc32(crc, reinterpret_cast<const Bytef*>(s.data()), static_cast<uInt>(s.size()));
    }
    return static_cast<std::uint64_t>(crc) % 79ULL;
}

int main() {

  using clock = std::chrono::steady_clock;
  
    std::mt19937_64 mt(0x14121546ULL);

    auto t_start = clock::now();
    
    for (int i = 0; i < 10; ++i) {
        std::uint32_t test_num = static_cast<std::uint32_t>(mt());
        std::cout << test_num << '\n';
    }

    auto t_end = clock::now();    
    auto elapsed = std::chrono::duration_cast<std::chrono::nanoseconds>(t_end - t_start);
    std::cout << "Dauer: " << elapsed.count() << " ns\n";
    
    return 0;
}

  
  
