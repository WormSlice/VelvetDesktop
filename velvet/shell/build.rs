fn main() {
    velvet_hlsl::build("shaders");
    velvet_hlsl::build("fx");
    velvet_hlsl::resources("../app/velvet.ico", "Velvet Desktop");
}
