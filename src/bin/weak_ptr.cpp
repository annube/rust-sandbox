#include <memory>
#include <string>
#include <iostream>
#include <format>


struct Node {

  std::string name;
  std::weak_ptr<Node> parent;  
};

int main(int argc, char *argv[]) {
  


  auto child = std::make_shared<Node>("Worker-Thread-1");

  {
    auto parent = std::make_shared<Node>("Root-Server", std::weak_ptr<Node>());
    child->parent = parent;
  }    
  
  
  if (auto parent_ptr = child->parent.lock(); parent_ptr) {
    std::cout << std::format( "Child '{}' kennt seinen Parent : '{}'", child->name, parent_ptr->name) << std::endl;
  } else {
    std::cout << "Der Parent existiert nicht mehr!" << std::endl;
  }    
  
}  
