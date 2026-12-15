<h1 align="center" style="color: cyan;">Resumen del proyecto</h1>
# Resumen del proyecto
- Esto es un proyecto de 42 Fundación telefónica, como outer core, llamado SCOP en donde se ha de realizar un visor 3D de archivos .obj standard de la industria en C++ y Vulkan.

<h1 align="center" style="color: cyan;">Mapa de archivos</h1>

## Implementación principal
- /Vulkan_C++/src/main.cpp: Punto de entrada principal de la aplicación
- /Vulkan_C++/src/utils.cpp: Implementación de funciones errores Vulkan y lectura de archivos .obj
- /Vulkan_C++/src/time.cpp: Sistema de gestión de tiempo
- /Vulkan_C++/src/mvp.cpp: Sistema Modelo-Vista-Proyección
- /Vulkan_C++/src/parser.cpp: Analizador de archivos .obj
- /Vulkan_C++/src/Obj.cpp: Cargador de objetos 3D
- /Vulkan_C++/src/Vect3.cpp: Matemáticas de vectores 3D
- /Vulkan_C++/src/Matrix.tpp: Implementación de plantillas de matrices
- /Vulkan_C++/src/vulkan_init.cpp: Inicialización de Vulkan
- /Vulkan_C++/src/sdl2.cpp: Integración con SDL2 para terminales 42
- /Vulkan_C++/src/sdl3.cpp: Integración con SDL3 para SDK descargado Vulkan

## Archivos de encabezado
- /Vulkan_C++/src/utils.hpp: Declaraciones de funciones utilitarias
- /Vulkan_C++/src/time.hpp: Declaraciones del sistema de tiempo
- /Vulkan_C++/src/mvp.hpp: Declaraciones del sistema MVP
- /Vulkan_C++/src/parser.hpp: Declaraciones del analizador .obj
- /Vulkan_C++/src/Obj.hpp: Declaraciones del cargador de objetos 3D
- /Vulkan_C++/src/Vect3.hpp: Declaraciones de matemáticas de vectores 3D
- /Vulkan_C++/src/Matrix.hpp: Declaraciones de operaciones con matrices
- /Vulkan_C++/src/Interface.hpp: Declaraciones de la interfaz principal
- /Vulkan_C++/src/ScopState.hpp: Gestión del estado de la aplicación
- /Vulkan_C++/src/vulkan_init.hpp: Declaraciones de inicialización de Vulkan
- /Vulkan_C++/src/sdl2.hpp: Declaraciones de integración con SDL2
- /Vulkan_C++/src/sdl3.hpp: Declaraciones de integración con SDL3

## Shaders
- /Vulkan_C++/src/shaders/shader.vert: Shader de vértices para renderizado 3D
- /Vulkan_C++/src/shaders/shader.frag: Shader de fragmentos para coloración

## Archivos de la raíz
- /Vulkan_C++/Makefile: Archivo de construcción
- /Vulkan_C++/CMakeLists.txt: Archivo de configuración de CMake
- /Vulkan_C++/FugasMemoria.md: Documentación sobre fugas de memoria
- /Vulkan_C++/scop.supp: Archivo de supresión para Valgrind

## Archivos en Resources
- /Vulkan_C++/resources/* Todos los archivos .obj o .mtl de objetos 3d para probar. Ignorarlos.


<!-- ========================================== -->
<!--              BLOQUE: Programa Base         -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">Programa Base</h1>

## <span style="color: yellow;">src/Interface.hpp</span>
<div style="color: blue;">

Interface para no repetir código en sobrecarga de operadores output <<

</div>

<span style="color: green;">virtual void stream_insert(std::ostream &out) const = 0</span>
```
Función miembro virtual pura que define la inserción de un objeto Interface en un flujo de salida. Debe ser implementada por las clases derivadas.
```

<span style="color: green;">virtual ~Interface(void) = default</span>
```
Destructor virtual de la clase Interface. Se define como default para permitir la destrucción correcta de objetos derivados a través de un puntero base.
```

<span style="color: green;">std::ostream &operator<<(std::ostream &out, const Interface &operand)</span>
```
Sobrecarga del operador de inserción para objetos Interface. Llama a operand.stream_insert(out) para escribir el objeto en el flujo de salida y devuelve dicho flujo.
```

<br>
<br>

## <span style="color: yellow;">src/main.cpp</span>
<div style="color: blue;">

Inicio del programa en donde se hará /scop objeto.obj en donde:
1. se inicializará Vulkan
2. Se le hará correr hasta que se cierre la ventana o Control C
3. Se limpiará todo lo reservado.

</div>

<span style="color: green;">int main(int ac, char** av)</span>
```
Punto de entrada del programa. Ejecuta scop dentro de un try y, si captura una std::runtime_error, escribe su mensaje en std::cerr y devuelve 1; en caso contrario devuelve 0.
```

<span style="color: green;">void scop(int ac, char** av)</span>
```
Valida que ac sea 2 y procesa av[1] con process_file. Inicializa VulkanInit, ejecuta scop.run con un ScopState cuyo start_time se obtiene con grab_time y apaga Vulkan. Después realiza una prueba de multiplicación y get_vertical_matrix con Matrix<2, 2>.
```

<span style="color: green;">Obj process_file(char* str)</span>
```
Abre el archivo OBJ indicado por str y lanza std::runtime_error si no se puede abrir. Lee el archivo línea a línea pasándolas a store_obj_data, centra el objeto con calculate_center y move_to_center, y devuelve el Obj resultante.
```




<br>
<br>

## <span style="color: yellow;">src/ScopState.hpp</span>
<div style="color: blue;">

Sirve para controlar el estado del programa con variables "globales" en el.

</div>

Declara el struct `ScopState` con los miembros `start_time` (`std::chrono::steady_clock::time_point`), `y_angle` (`float`, inicializado a 0.0f en radianes) y `cam_z` (`float`, inicializado a 2.0f), además de la constante `PI` (`constexpr float`).

<br>
<br>

## <span style="color: yellow;">src/parser.hpp | src/parser.cpp</span>
<div style="color: blue;">

Parsea el archivo .obj de tal manera que busca los puntos v y las caras f de dicho archivo para meterlos en la
clase OBJ

</div>


<span style="color: green;">void store_triangle_points(Obj& obj3D, std::string& sub_token, size_t vertex_number, uint32_t& first, uint32_t& prev)</span>
```
Convierte sub_token a índice de vértice y resuelve los índices negativos respecto al final de los vértices actuales. Guarda el primer y segundo vértice en first y prev, y a partir del tercero inserta el triángulo (first, prev, idx) en obj3D, actualizando prev.
```

<span style="color: green;">void store_faces(Obj& obj3D, std::istringstream& words, std::string& something)</span>
```
Recorre los tokens de una línea de caras y separa cada grupo por '/' en vértice, textura y normal. Para cada vértice llama a store_triangle_points, ignorando las coordenadas de textura y las normales.
```

<span style="color: green;">void store_vertex(Obj& obj3D, std::istringstream& words, std::string& something)</span>
```
Lee tres coordenadas x, y, z de words. Si hay datos extra tras ellas descarta la línea; si no, inserta el Vect3 resultante en obj3D con el siguiente índice del mapa.
```

<span style="color: green;">void store_obj_data(const std::string& line, Obj& obj3D)</span>
```
Extrae el tipo de la línea OBJ. Si es "v" llama a store_vertex y si es "f" llama a store_faces; cualquier otro tipo se ignora.
```
<br>
<br>

## <span style="color: yellow;">src/Obj.hpp | src/Obj.cpp</span>
<div style="color: blue;">

Es la clase OBJ con sus métodos en donde se almacenan en un contenedor MAP los vértices del mismo, y en un VECT los índices de las caras de dichos puntos. Más el centro en x,y,z de dicho objeto.

</div>

<span style="color: green;">Obj::Obj(void)</span>
```
Constructor por defecto de Obj. No inicializa explícitamente los miembros _points, _polygon_indexes ni _center.
```

<span style="color: green;">Obj::Obj(VMAP points, VINDEX polygon_indexes)</span>
```
Constructor de Obj que inicializa _points con points y _polygon_indexes con polygon_indexes.
```

<span style="color: green;">Obj::Obj(const Obj &other)</span>
```
Constructor de copia de Obj. Copia _points y _polygon_indexes de other.
```

<span style="color: green;">Obj& Obj::operator=(const Obj &other)</span>
```
Sobrecarga del operador de asignación de Obj. Si no es autoasignación, copia _points y _polygon_indexes de other y devuelve *this.
```

<span style="color: green;">Obj::~Obj(void)</span>
```
Destructor de Obj. No realiza ninguna acción.
```

<span style="color: green;">size_t Obj::get_map_size(void) const</span>
```
Devuelve el número de elementos del mapa _points.
```

<span style="color: green;">const VMAP& Obj::get_points() const</span>
```
Devuelve una referencia constante al mapa _points de vértices.
```

<span style="color: green;">const VINDEX& Obj::get_polygon_indexes() const</span>
```
Devuelve una referencia constante al vector _polygon_indexes de índices de caras.
```

<span style="color: green;">const Vect3& Obj::get_center(void) const</span>
```
Devuelve una referencia constante al centro _center del objeto.
```

<span style="color: green;">void Obj::insert_vert3(size_t i, Vect3 vertex)</span>
```
Inserta el vértice vertex asociado al índice i en el mapa _points mediante emplace.
```

<span style="color: green;">void Obj::insert_findex(uint32_t num)</span>
```
Añade el índice de cara num al final del vector _polygon_indexes.
```

<span style="color: green;">uint32_t Obj::show_last_findex(void)</span>
```
Devuelve el último elemento del vector _polygon_indexes.
```

<span style="color: green;">void Obj::remove_findex(size_t num)</span>
```
Elimina los últimos num elementos del vector _polygon_indexes mediante pop_back.
```

<span style="color: green;">void Obj::calculate_center(void)</span>
```
Calcula el centro del objeto como el punto medio de los mínimos y máximos en X, Y y Z de todos sus vértices. Si _points está vacío no hace nada.
```

<span style="color: green;">void Obj::move_to_center(void)</span>
```
Desplaza cada vértice de _points restando las coordenadas de _center, centrando así el objeto en el origen.
```

<span style="color: green;">void Obj::stream_insert(std::ostream &out) const</span>
```
Escribe en el flujo los puntos del objeto con sus ids, los índices de caras agrupados de tres en tres y el centro. Activa std::showpoint para mostrar los decimales.
```
<br>
<br>


## <span style="color: yellow;">src/time.cpp / src/time.hpp</span>
<div style="color: blue;">

Se necesita para hacer la rotación y cálculo de movimiento. Obtiene la diferencia de tiempo transcurrido.

</div>

<span style="color: green;">std::chrono::steady_clock::time_point grab_time(void)</span>
```
Captura el tiempo actual utilizando std::chrono::steady_clock. Devuelve el punto en tiempo obtenido.
```

<span style="color: green;">std::chrono::duration<double> time_passed(std::chrono::steady_clock::time_point startTime)</span>
```
Calcula el tiempo transcurrido desde startTime hasta el momento actual. Devuelve la duración como un objeto std::chrono::duration<double>.
```

<br>
<br>

## <span style="color: yellow;">src/utils.hpp | src/utils.cpp</span>
<div style="color: blue;">

Utilidades de muestra de mensajes de error SDL y de lectura de archivo de texto

</div>

<span style="color: green;">std::string readTextFile(const std::string &filePath)</span>
```
Lee el contenido de un fichero de texto a un string. Retorna el contenido del archivo como un string o un empty string si el archivo no ha podido ser abierto.
```

<span style="color: green;">void showError(SDL_Window *window, const std::string &errorMessasge)</span>
```
Muestra un mensaje de error, asociado a la ventana SDL. Basada en errores de operación de SDL.
```

<br>
<br>


## <span style="color: yellow;">src/sdl2.hpp | src/sdl2.cpp</span>
<div style="color: blue;">

SDL2 y SDL3 es una librería para conectarse con el sistema operativo (el que sea) y ejecutar funciones de apertura de ventanas, o lo que sea. En ellas se capturan los eventos como cierre de ventana, pulsaciones de teclas, ratón, etc.. SDL2 es más antiguo pero se usa por que en 42 no existe SDL3. En caso de instalación local de SDL3 se utiliza esta.

</div>

<span style="color: green;">bool sdl2(VulkanInit& vulkanInit ,SDL_Event& event, ScopState& scopState)</span>
```
Procesa un evento SDL2. En SDL_QUIT detiene VulkanInit y devuelve false; en un redimensionado actualiza width y height y devuelve false. En SDL_KEYDOWN ajusta cam_z con W (+0.01f), S (-0.01f) o lo reinicia a 2.0f con F; devuelve true en el resto de casos.
```

## <span style="color: yellow;">src/sdl3.hpp | src/sdl3.cpp</span>

<span style="color: green;">bool sdl3(VulkanInit& vulkanInit,SDL_Event& event, ScopState& scopState)</span>
```
Procesa un evento SDL3. En SDL_EVENT_QUIT detiene VulkanInit y devuelve false; en SDL_EVENT_WINDOW_RESIZED actualiza width y height y devuelve false. En SDL_EVENT_KEY_DOWN ajusta cam_z con W (+0.01f), S (-0.01f) o lo reinicia a 2.0f con F; devuelve true en el resto de casos.
```















<!-- ========================================== -->
<!--              BLOQUE: VULKAN_INIT           -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">INICIALIZACION, RUN Y DESTRUCCION DE VULKAN</h1>


## <span style="color: yellow;">src/vulkan_init.hpp | src/vulkan_init.cpp</span>

<div style="color: blue;">

Es una estructura enorme, con muchos parametros en donde meteremos las variables y esctructuras necesarias
para inicializar vulkan y correr o liberarlo

</div>

<span style="color: green;">void VulkanInit::showError(const std::string &errorMessasge) const</span>
```
1. Muestra un cuadro de diálogo de error de SDL con el título "Error".
2. Usa SDL_ShowSimpleMessageBox con el mensaje recibido y la ventana actual.
3. Es la función interna usada por el resto de inicializaciones para informar de fallos.
```

<span style="color: green;">bool VulkanInit::initialize(Obj& obj3D)</span>
```
1. Inicializa el subsistema de vídeo de SDL (SDL2 o SDL3 según USING_SDL2).
2. Crea la ventana con SDL_WINDOW_VULKAN y SDL_WINDOW_RESIZABLE con width y height actuales (1280x720 por defecto).
3. Comprueba que la ventana se creó; si no, llama a showError y devuelve false.
4. Llama a initializeVulkan(obj3D); si falla ejecuta shutdown y devuelve false; si todo va bien devuelve true.
```

<span style="color: green;">void VulkanInit::shutdown()</span>
```
1. Espera a que la GPU esté inactiva con vkDeviceWaitIdle si hay device.
2. Destruye semáforos, command pools, pipeline, shaders y el swapchain (destroySwapchain).
3. Destruye el vertex buffer y el allocator de VMA, la surface, el device y la instancia; ejecuta volkFinalize.
4. Destruye la ventana SDL y llama a SDL_Quit. Se invoca también cuando initializeVulkan falla.
```

<span style="color: green;">void VulkanInit::run(ScopState& scopState)</span>
```
1. Pone running a true y entra en un bucle mientras running siga activo.
2. Procesa los eventos pendientes con SDL_PollEvent, delegando en sdl2 o sdl3 según la compilación.
3. Limita el bucle a unos 60 fps con SDL_Delay(16).
4. Llama a render(scopState) en cada iteración para dibujar un fotograma.
```

<span style="color: green;">bool VulkanInit::initializeVulkan(Obj& obj3D)</span>
```
1. Crea la instancia, la surface, elige la GPU física y busca la familia de queues gráficas (createVulkanInstance, createSurface, findPhysicalDevice, findGraphicsQueue).
2. Abre el device lógico, inicializa VMA y crea el vertex buffer con los datos del OBJ (createDevice, initializeVMA, createVertexBuffer).
3. Crea el swapchain, compila los shaders y construye el pipeline gráfico (createSwapchain, createShaders, createGraphicsPipeline).
4. Crea los recursos de sincronización y los command buffers (createSyncResources, createCommandBuffers); ante cualquier fallo muestra el error y devuelve false.
```

<span style="color: green;">bool VulkanInit::createVulkanInstance()</span>
```
1. Inicializa Volk (volkInitialize) para resolver dinámicamente las funciones de Vulkan, ya que no hay SDK instalado.
2. Rellena VkApplicationInfo con la versión Vulkan 1.3 y obtiene las extensiones necesarias de SDL (SDL_Vulkan_GetInstanceExtensions).
3. Configura VkInstanceCreateInfo sin capas de validación.
4. Llama a vkCreateInstance para obtener vulkanInstance y después volkLoadInstance para cargar el resto de funciones.
```

<span style="color: green;">bool VulkanInit::createSurface()</span>
```
1. Crea la superficie de dibujo (VkSurfaceKHR) asociada a la ventana SDL.
2. Usa SDL_Vulkan_CreateSurface; la firma cambia entre SDL2 y SDL3.
3. Guarda el handle en surface y devuelve false con showError si falla.
```

<span style="color: green;">VkPhysicalDevice VulkanInit::findPhysicalDevice()</span>
```
1. Enumera las GPUs disponibles con vkEnumeratePhysicalDevices.
2. Elige por defecto la primera y busca una VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU para preferir la dedicada.
3. Consulta los formatos de surface soportados y comprueba que incluyan swapchainFormat (VK_FORMAT_B8G8R8A8_SRGB).
4. Devuelve la GPU elegida o nullptr si el formato no está soportado.
```

<span style="color: green;">bool VulkanInit::findGraphicsQueue()</span>
```
1. Enumera las familias de queues de la GPU con vkGetPhysicalDeviceQueueFamilyProperties2.
2. Recorre cada familia comprobando soporte de presentación en la surface (vkGetPhysicalDeviceSurfaceSupportKHR).
3. Busca una familia que además tenga el bit VK_QUEUE_GRAPHICS_BIT.
4. Guarda su índice en gfxQueueFamIdx y devuelve true; si no encuentra ninguna devuelve false.
```

<span style="color: green;">bool VulkanInit::createDevice(VkPhysicalDevice physicalDevice)</span>
```
1. Prepara la cola gráfica con prioridad 1.0f y su índice gfxQueueFamIdx.
2. Consulta las features disponibles (Vulkan 1.2/1.3) y exige dynamicRendering, synchronization2 y timelineSemaphore.
3. Crea el device lógico con vkCreateDevice habilitando la extensión VK_KHR_SWAPCHAIN_EXTENSION_NAME.
4. Obtiene el handle de la cola con vkGetDeviceQueue y lo guarda en gfxQueue.
```

<span style="color: green;">bool VulkanInit::initializeVMA()</span>
```
1. Configura VmaVulkanFunctions con vkGetInstanceProcAddr y vkGetDeviceProcAddr de Volk.
2. Rellena VmaAllocatorCreateInfo con flags de buffer device address, physicalDevice, device, instance y VulkanVersion.
3. Llama a vmaCreateAllocator y guarda el allocator en vmaAllocator.
4. No reserva memoria todavía; solo prepara el sistema de allocación para vmaCreateBuffer y vmaCreateImage.
```

<span style="color: green;">bool VulkanInit::createVertexBuffer(Obj& obj3D)</span>
```
1. Obtiene points e indexes del Obj y falla si alguno está vacío.
2. Construye un vector de Vect3 recorriendo _polygon_indexes, buscando cada vértice en el mapa y sumando vertexCount.
3. Crea el VkBuffer con VMA en modo AUTO, acceso secuencial desde CPU y MAPPED, de tamaño sizeof(Vect3)*indexes.size().
4. Copia los vértices con memcpy al pMappedData y hace vmaFlushAllocation para que la GPU vea los datos.
```

<span style="color: green;">bool VulkanInit::createSwapchain(uint32_t width, uint32_t height)</span>
```
1. Guarda swapchainWidth/Height y consulta las capacidades de la surface con vkGetPhysicalDeviceSurfaceCapabilitiesKHR.
2. Crea el swapchain con swapchainFormat, color space SRGB, extensión width x height, una capa y present mode FIFO (V-Sync).
3. Obtiene las imágenes del swapchain y crea sus VkImageView 2D de color; crea un semáforo renderCompleteSemaphores por imagen.
4. Crea la imagen de profundidad (depthFormat) con VMA y su VkImageView para el Z-buffer.
```

<span style="color: green;">void VulkanInit::destroySwapchain()</span>
```
1. Destruye todos los image views del swapchain y limpia el vector.
2. Destruye los semáforos de render completo y limpia el vector.
3. Destruye el swapchain si existe y lo pone a nullptr.
4. Destruye el image view de profundidad y la imagen de profundidad con vmaDestroyImage.
```

<span style="color: green;">VkShaderModule VulkanInit::createShaderModule(const std::string &fileName, shaderc_shader_kind kind) const</span>
```
1. Lee el shader GLSL desde "src/shaders/" + fileName con readTextFile y falla si está vacío.
2. Compila el código a SPIR-V con shaderc para Vulkan 1.3 y SPIR-V 1.6, con optimización de rendimiento.
3. Comprueba el estado de compilación y muestra el error de shaderc si falla.
4. Crea el VkShaderModule con vkCreateShaderModule pasando el binario SPIR-V y lo devuelve.
```

<span style="color: green;">bool VulkanInit::createShaders()</span>
```
1. Crea el shader de vértices a partir de "shader.vert" con shaderc_vertex_shader.
2. Crea el shader de fragmentos a partir de "shader.frag" con shaderc_fragment_shader.
3. Guarda ambos módulos en vertShader y fragShader y devuelve false si alguno falla.
```

<span style="color: green;">VkPipeline VulkanInit::createGraphicsPipeline()</span>
```
1. Crea el pipeline layout con un push constant de 16 floats (matriz MVP) para el vertex shader; define las etapas de shader con vertShader y fragShader.
2. Configura la entrada de vértices (binding 0, stride sizeof(Vect3), atributo 0 como R32G32B32_SFLOAT) y la topología TRIANGLE_LIST.
3. Activa depth test/write con COMPARE_OP_LESS, viewport/scissor dinámicos, rasterizado FILL con cull back y front face clockwise, sin multisampling ni blending.
4. Configura VkPipelineRenderingCreateInfo con swapchainFormat y depthFormat y crea el pipeline con vkCreateGraphicsPipelines usando dynamic rendering.
```

<span style="color: green;">bool VulkanInit::createSyncResources()</span>
```
1. Crea el timelineSemaphore con valor inicial MaxFramesInFlight para sincronizar CPU y GPU por contador.
2. Recorre frameResources creando un semáforo binario imageAcquiredSemaphore por cada frame en vuelo.
3. Estos semáforos avisan de cuándo el swapchain entrega una imagen lista para dibujar.
```

<span style="color: green;">bool VulkanInit::createCommandBuffers()</span>
```
1. Por cada FrameResources crea un VkCommandPool asociado a gfxQueueFamIdx.
2. Asigna un VkCommandBuffer primario por frame con vkAllocateCommandBuffers.
3. El pool permite resetear y reutilizar los comandos de cada fotograma de forma eficiente.
4. Devuelve false y muestra el error si falla la creación del pool o del buffer.
```

<span style="color: green;">void VulkanInit::render(ScopState& scopState)</span>
```
1. Si requireSwapchainRecreate está activo, espera a la GPU, destruye y recrea el swapchain; calcula frameResIndex, signalValue/waitValue, espera el timelineSemaphore y resetea el command pool.
2. Adquiere una imagen con vkAcquireNextImageKHR, gestiona OUT_OF_DATE/SUBOPTIMAL, comienza el command buffer y aplica barreras de layout a color y profundidad.
3. Inicia el rendering dinámico, configura viewport/scissor, enlaza pipeline y vertex buffer, envía la matriz MVP por push constants y dibuja con vkCmdDraw(vertexCount); termina con vkCmdEndRendering y barrera a PRESENT_SRC_KHR.
4. Envía los comandos con vkQueueSubmit2 usando los semáforos de adquisición, render completo y timeline, y presenta la imagen con vkQueuePresentKHR.
```

<span style="color: green;">void VulkanInit::set_running(bool b)</span>
```
Asigna el valor b al miembro running, que controla el bucle de VulkanInit::run.
```

<span style="color: green;">void VulkanInit::set_width(uint32_t w)</span>
```
Asigna el valor w al miembro width de la ventana.
```

<span style="color: green;">void VulkanInit::set_height(uint32_t h)</span>
```
Asigna el valor h al miembro height de la ventana.
```

<span style="color: green;">uint32_t VulkanInit::get_width(void)</span>
```
Devuelve el ancho actual de la ventana almacenado en width.
```

<span style="color: green;">uint32_t VulkanInit::get_height(void)</span>
```
Devuelve el alto actual de la ventana almacenado en height.
```


<!-- ========================================== -->
<!--              BLOQUE: MATEMATICAS           -->
<!-- ========================================== -->

<br>
<br>
<br>

<h1 align="center" style="color: cyan;">Matemáticas con matrices</h1>


## <span style="color: yellow;">src/Vect3.hpp | src/Vect3.cpp</span>

<div style="color: blue;">

Definición de un punto en 3D con su X,Y,Z y las operaciones con ellos

</div>

<span style="color: green;">Vect3::Vect3(void)</span>
```
Constructor por defecto de Vect3. Inicializa _x, _y y _z a 0.0f.
```

<span style="color: green;">Vect3::Vect3(float x, float y, float z)</span>
```
Constructor de Vect3 que inicializa _x, _y y _z con los valores x, y y z.
```

<span style="color: green;">Vect3::Vect3(const Vect3 &other)</span>
```
Constructor de copia de Vect3. Copia _x, _y y _z de other.
```

<span style="color: green;">Vect3& Vect3::operator=(const Vect3& other)</span>
```
Sobrecarga del operador de asignación de Vect3. Si no es autoasignación, copia _x, _y y _z de other y devuelve *this.
```

<span style="color: green;">Vect3::~Vect3(void)</span>
```
Destructor de Vect3. No realiza ninguna acción.
```

<span style="color: green;">float Vect3::get_x(void) const</span>
```
Devuelve el valor de la coordenada _x.
```

<span style="color: green;">float Vect3::get_y(void) const</span>
```
Devuelve el valor de la coordenada _y.
```

<span style="color: green;">float Vect3::get_z(void) const</span>
```
Devuelve el valor de la coordenada _z.
```

<span style="color: green;">void Vect3::set_x(float x)</span>
```
Asigna el valor x a la coordenada _x.
```

<span style="color: green;">void Vect3::set_y(float y)</span>
```
Asigna el valor y a la coordenada _y.
```

<span style="color: green;">void Vect3::set_z(float z)</span>
```
Asigna el valor z a la coordenada _z.
```

<span style="color: green;">Vect3 Vect3::operator+(const Vect3& other) const</span>
```
Suma componente a componente this con other. Devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">Vect3& Vect3::operator+=(const Vect3& other)</span>
```
Suma componente a componente other sobre this. Devuelve una referencia a *this.
```

<span style="color: green;">Vect3 Vect3::operator-(const Vect3& other) const</span>
```
Resta componente a componente other a this. Devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">Vect3& Vect3::operator-=(const Vect3& other)</span>
```
Resta componente a componente other sobre this. Devuelve una referencia a *this.
```

<span style="color: green;">Vect3 Vect3::operator*(float num) const</span>
```
Multiplica cada componente de this por el escalar num. Devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">Vect3& Vect3::operator*=(float num)</span>
```
Multiplica cada componente de this por el escalar num. Devuelve una referencia a *this.
```

<span style="color: green;">Vect3 operator*(float num, const Vect3& other)</span>
```
Sobrecarga del producto escalar por vector con el escalar a la izquierda. Devuelve other * num.
```

<span style="color: green;">Vect3 Vect3::operator/(float num) const</span>
```
Divide cada componente de this entre num. Si num es 0.0f devuelve una copia de *this sin modificar.
```

<span style="color: green;">Vect3& Vect3::operator/=(float num)</span>
```
Divide cada componente de this entre num. Si num es 0.0f no modifica el vector y devuelve *this.
```

<span style="color: green;">std::ostream& operator<<(std::ostream &out, const Vect3 &v3)</span>
```
Sobrecarga del operador de inserción para objetos Vect3. Activa std::showpoint y escribe las coordenadas x, y y z en el flujo de salida.
```


<br>
<br>


## <span style="color: yellow;">src/Matrix.hpp | src/Matrix.tpp</span>

<div style="color: blue;">

Las matrices necesarias son de 4x4, pero está diseñado el código para aceptar cualquier tipo de matriz NxM.
Se tratan como una clase, con sus operaciones de multiplicación por otras matrices y escalares.

</div>

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
Matrix<Rows, Cols>::Matrix(void)

</div>

```
Constructor por defecto de Matrix. Inicializa todos los elementos de la matriz a 0.0f.
```
<div style="color: green;">

template<size_t Rows, size_t Cols><br>
Matrix<Rows, Cols>::Matrix(const Matrix& M)

</div>

```
Constructor de copia de Matrix. Copia el array de elementos de la matriz M.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
Matrix<Rows, Cols>& Matrix<Rows, Cols>::operator=(const Matrix<Rows, Cols>& M)

</div>

```
Sobrecarga del operador de asignación. Copia el array de elementos de M en la matriz actual y devuelve una referencia a *this.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
Matrix<Rows, Cols>::~Matrix(void)

</div>

```
Destructor de Matrix. No realiza ninguna acción.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br> 
const std::array<float, Rows * Cols>& Matrix<Rows, Cols>::get_matrix(void) const

</div>

```
Devuelve una referencia constante al array de elementos de la matriz en orden horizontal.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
bool Matrix<Rows, Cols>::set_matrix(size_t row, size_t col, float num)

</div>

```
Asigna el valor num a la posición (row, col) de la matriz. Si row o col están fuera de rango devuelve false sin modificar la matriz; en caso contrario devuelve true.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
void Matrix<Rows, Cols>::set_identity(void)

</div>

```
Convierte la matriz en una matriz identidad. Para el caso 4x4 usa un array constante predefinido y para el resto rellena con 1.0f la diagonal y 0.0f el resto.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
const std::array<float, Rows * Cols> Matrix<Rows, Cols>::get_vertical_matrix(void) const

</div>

```
Devuelve una copia del array de elementos de la matriz recorrido por columnas, es decir, en orden vertical.
```

<div style="color: green;">

template<size_t Rows, size_t Cols><br>
template<size_t otherCols> Matrix<Rows, otherCols> Matrix<Rows, Cols>::operator*(const Matrix<Cols, otherCols>& M) const

</div>

```
Multiplica la matriz actual por la matriz M. Devuelve una nueva Matrix de dimensiones Rows x otherCols con el producto calculado.
```

<span style="color: green;">friend std::ostream& operator<<(std::ostream& out, const Matrix<Rows, Cols>& M)</span>
```
Sobrecarga del operador de inserción para objetos Matrix. Escribe todos los elementos de la matriz en el flujo de salida separados por ", " y devuelve el flujo.
```


<br>
<br>


## <span style="color: yellow;">src/mvp.hpp | src/mvp.cpp</span>
<div style="color: blue;">

Aquí se calculan las matrices de Rotación, Translación y escala, como la de proyección (cámara)

</div>

<span style="color: green;">Matrix<4, 4> translation_matrix(float t)</span>
```
Crea una matriz de traslación 4x4 identidad con un desplazamiento fijo de 0.5f en la posición (2, 3). El parámetro t no se utiliza.
```

<span style="color: green;">Matrix<4, 4> rotation_matrix(float angle)</span>
```
Crea una matriz de rotación 4x4 alrededor del eje Y usando cos(angle) y sin(angle). Mantiene la identidad en las demás componentes.
```

<span style="color: green;">Matrix<4, 4> scale_matrix(float s)</span>
```
Crea una matriz de escalado 4x4 identidad con el factor s aplicado en la diagonal (0, 0), (1, 1) y (2, 2).
```

<span style="color: green;">Matrix<4, 4> translation_view(ScopState& scopState)</span>
```
Crea una matriz de vista 4x4 identidad con la traslación en (2, 3) igual a scopState.cam_z.
```

<span style="color: green;">Matrix<4, 4> persp(VulkanInit& vulkanInit, ScopState& scopState)</span>
```
Construye una matriz de proyección en perspectiva 4x4 usando un FOV de 45 grados, el aspect ratio de vulkanInit, near 0.1f y far 100.0f. Ajusta el eje Y con -f para Vulkan.
```

<span style="color: green;">Matrix<4, 4> calculate_mvp(VulkanInit& vulkanInit, ScopState& scopState)</span>
```
Calcula el tiempo transcurrido desde start_time y actualiza start_time y y_angle (rotación en Y, limitada a 2*PI con fmod). Compone Model (traslación, rotación y escala), vista y perspectiva, y devuelve perspective * Tview * Model.
```

