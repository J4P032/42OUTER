> [!NOTE]
> # Resumen del proyecto
> - Esto es un proyecto de 42 Fundación telefónica, como outer core, llamado SCOP en donde se ha de realizar un visor 3D de archivos .obj standard de la industria en Vulkan.
> - El proyecto se duplica en dos lenguajes. Uno C++ y otro haciendo lo mismo en Rust.

> [!TIP]
> En proyecto está dividido en estos directorios:
- Documentacion
```
Aquí se muestra el pdf del proyecto más url de como utilizar vulkan en youtube como en pdf (no se siguieron mucho ya que la mayoría se hizo con explicaciones de Gemini a las que fueron aplicados comentarios en las mismas funciones)
```
- Vulkan_C++
```
Todo el proyecto en C++, hasta mostrar el objeto cargado rotando en su centro y con textura sin mesh smooth de sus normales.
```
- Vulkan_learn
```
El tutorial de youtube, no funcionaba, y tuve que arreglarlo con Gemini. En el se inicializa todo Vulkan para renderizar por shader un triángulo de colores. Es básico para entender todo y tiene comentarios asociados
```
- vulkan_rust
```
Es el mismo proyecto que en C++, pero llevado a Rust, PERO con SDL2, ya que no está tan avanzado en Rust el SDL3. La idea es avanzar más sobre el de C++ y poner algunas features más. Por ahora está solo mostrando sin perspectiva el objeto en malla de vértices
```