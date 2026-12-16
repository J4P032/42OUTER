<h1 align="center" style="color: cyan;">Resumen del proyecto</h1>
# Resumen del proyecto
- Esto es un proyecto de 42 Fundación telefónica, como outer core, llamado SCOP en donde se ha de realizar un visor 3D de archivos .obj standard de la industria, en este caso implementado en Rust y Vulkan.

<h1 align="center" style="color: cyan;">Mapa de archivos</h1>

## Implementación principal
- /vulkan_rust/src/main.rs: Punto de entrada principal de la aplicación
- /vulkan_rust/src/lib.rs: Declaración de módulos de la librería
- /vulkan_rust/src/scopstate.rs: Gestión del estado de la aplicación y del tiempo
- /vulkan_rust/src/sdl2.rs: Integración con SDL2 para la gestión de eventos
- /vulkan_rust/src/parser.rs: Analizador de archivos .obj
- /vulkan_rust/src/obj.rs: Cargador y almacenamiento de objetos 3D
- /vulkan_rust/src/vect3.rs: Matemáticas de vectores 3D
- /vulkan_rust/src/matrix.rs: Operaciones con matrices genéricas
- /vulkan_rust/src/mvp.rs: Sistema Modelo-Vista-Proyección
- /vulkan_rust/src/vulkan_api.rs: Inicialización, renderizado y destrucción de Vulkan

## Shaders
- /vulkan_rust/src/shaders/shader.vert: Shader de vértices para renderizado 3D
- /vulkan_rust/src/shaders/shader.frag: Shader de fragmentos para coloración
- /vulkan_rust/src/shaders/vert.spv: Shader de vértices compilado a SPIR-V
- /vulkan_rust/src/shaders/frag.spv: Shader de fragmentos compilado a SPIR-V

## Archivos de la raíz
- /vulkan_rust/Makefile: Archivo de construcción y generación de Cargo.toml

<!-- ========================================== -->
<!--              BLOQUE: Programa Base         -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">Programa Base</h1>

## <span style="color: yellow;">src/lib.rs</span>
<div style="color: blue;">

Declara los módulos que forman la librería del proyecto y que después se incluyen desde main.rs con `use vulkan_rust::...`. No necesita ser incluido con `mod` en main.rs porque Cargo lo detecta automáticamente.

</div>

```
#![allow(warnings)] //remove warning msg.
pub mod vect3;
pub mod parser;
pub mod obj;
pub mod matrix;
pub mod mvp;
pub mod scopstate;
pub mod vulkan_api;
pub mod sdl2;
```

<br>
<br>

## <span style="color: yellow;">src/main.rs</span>
<div style="color: blue;">

Inicio del programa en donde se hará ./scop objeto.obj en donde:
1. se inicializará Vulkan
2. Se le hará correr hasta que se cierre la ventana o Control C
3. Se limpiará todo lo reservado.

</div>

<span style="color: green;">fn process_file(str: &str, obj3d: &mut Obj) -> Result<(), &'static str></span>
```
Abre el archivo OBJ indicado por str con File::open y lanza un error si no se puede abrir. Lee el archivo línea a línea con BufReader y pasa cada línea a store_obj_data. Al terminar llama a calculate_center y move_to_center sobre obj3d y devuelve Ok(()).
```

<span style="color: green;">fn scop(args: &Vec<String>) -> Result<(), &'static str></span>
```
Valida que args.len() sea 2. Crea un Obj vacío con Obj::empty, procesa args[1] con process_file y propaga el error si falla. Inicializa VulkanApi::new, y si initialize(obj3d) devuelve true crea un ScopState con ScopState::new y llama a run. Finalmente llama a shutdown.
```

<span style="color: green;">fn main() -> ExitCode</span>
```
Recoge los argumentos con std::env::args().collect en un Vec<String>. Llama a scop(&args); si devuelve Err, imprime el mensaje y devuelve ExitCode::from(1), permitiendo que se ejecuten los destructores. En caso contrario devuelve ExitCode::from(0).
```

<br>
<br>

## <span style="color: yellow;">src/scopstate.rs</span>
<div style="color: blue;">

Sirve para controlar el estado del programa con variables "globales" en él y para gestionar el tiempo transcurrido mediante Instant.

</div>

Declara el struct `ScopState` con los miembros `start_time` (`std::time::Instant`), `y_angle` (`f32`, inicializado a 0.0 en radianes) y `cam_z` (`f32`, inicializado a 2.0). Importa `PI` de `std::f32::consts`.

<span style="color: green;">ScopState::new() -> Self</span>
```
Inicializa start_time con Instant::now(), y_angle a 0.0 y cam_z a 2.0.
```

<span style="color: green;">ScopState::get_start_time(&self) -> Instant</span>
```
Devuelve una copia del instante de inicio almacenado en start_time.
```

<span style="color: green;">ScopState::get_y_angle(&self) -> f32</span>
```
Devuelve el ángulo actual de rotación en Y.
```

<span style="color: green;">ScopState::get_camz(&self) -> f32</span>
```
Devuelve la posición actual de la cámara en Z.
```

<span style="color: green;">ScopState::grab_time(&mut self)</span>
```
Actualiza start_time con Instant::now().
```

<span style="color: green;">ScopState::set_y_angle(&mut self, seconds: std::time::Duration)</span>
```
Suma a y_angle seconds.as_secs_f32() * PI y aplica módulo 2*PI para mantener el ángulo limitado.
```

<span style="color: green;">ScopState::set_camz(&mut self, z: f32)</span>
```
Asigna el valor z a cam_z.
```

<br>
<br>

## <span style="color: yellow;">src/parser.rs</span>
<div style="color: blue;">

Parsea el archivo .obj de tal manera que busca los puntos v y las caras f de dicho archivo para meterlos en la clase Obj. Soporta triángulos y polígonos de 4 vértices triangulándolos.

</div>

<span style="color: green;">fn store_triangle_points(obj3d: &mut Obj, valor: u32, num_tokens: usize, vertex_number: usize, first: &mut u32, third: &mut u32)</span>
```
Gestiona los vértices de una cara. Si la línea tiene 5 tokens (4 vértices), guarda el primero en first y el tercero en third, y a partir del cuarto vértice inserta los triángulos (first, third, valor); para los tres primeros inserta valor. Si son 3 vértices inserta valor directamente.
```

<span style="color: green;">fn store_faces(obj3d: &mut Obj, word: &mut SplitWhitespace, num_tokens: usize)</span>
```
Recorre los tokens de una línea de caras y separa cada grupo por '/' en vértice, textura y normal. Para el primer subtoken intenta parsearlo como u32 y llama a store_triangle_points. Ignora las coordenadas de textura y las normales, e incrementa vertex_number por cada token.
```

<span style="color: green;">fn store_vertex(obj3d: &mut Obj, word: &mut SplitWhitespace)</span>
```
Lee tres coordenadas x, y, z de word y las parsea a f32 con una closure parse. Si las tres son válidas crea un Vect3 y lo inserta en obj3d con el índice actual de map_len.
```

<span style="color: green;">pub fn store_obj_data(line: String, obj3d: &mut Obj)</span>
```
Cuenta los tokens de la línea con split_whitespace().count() y descarta las líneas con menos de 4 o más de 5 tokens. Extrae la etiqueta inicial: si es "v" llama a store_vertex y si es "f" llama a store_faces; cualquier otra se ignora.
```

<br>
<br>

## <span style="color: yellow;">src/obj.rs</span>
<div style="color: blue;">

Es la clase OBJ con sus métodos en donde se almacenan en un BTreeMap los vértices del mismo, y en un Vec los índices de las caras de dichos puntos. Más el centro en X, Y y Z de dicho objeto.

</div>

<span style="color: green;">Obj::empty() -> Self</span>
```
Constructor que crea un BTreeMap de puntos vacío, un Vec de índices vacío y un centro en (0.0, 0.0, 0.0).
```

<span style="color: green;">Obj::new(points: BTreeMap<usize, Vect3>, polygon_indexes: Vec<u32>) -> Self</span>
```
Constructor de Obj que inicializa _points con points, _polygon_indexes con polygon_indexes y _center a (0.0, 0.0, 0.0).
```

<span style="color: green;">Obj::map_len(&self) -> usize</span>
```
Devuelve el número de elementos del mapa _points.
```

<span style="color: green;">Obj::get_points(&self) -> &BTreeMap<usize, Vect3></span>
```
Devuelve una referencia constante al mapa _points de vértices.
```

<span style="color: green;">Obj::get_polygon_indexes(&self) -> &Vec<u32></span>
```
Devuelve una referencia constante al vector _polygon_indexes de índices de caras.
```

<span style="color: green;">Obj::mapa(&self) -> &BTreeMap<usize, Vect3></span>
```
Devuelve una referencia constante al mapa de puntos _points.
```

<span style="color: green;">Obj::vector(&self) -> &Vec<u32></span>
```
Devuelve una referencia constante al vector de índices _polygon_indexes.
```

<span style="color: green;">Obj::get_center(&self) -> &Vect3</span>
```
Devuelve una referencia constante al centro _center del objeto.
```

<span style="color: green;">Obj::map_insert(&mut self, i: usize, v: Vect3)</span>
```
Inserta el vértice v asociado al índice i en el mapa _points.
```

<span style="color: green;">Obj::vec_insert(&mut self, i: u32)</span>
```
Añade el índice de cara i al final del vector _polygon_indexes.
```

<span style="color: green;">Obj::calculate_center(&mut self)</span>
```
Calcula el centro del objeto como el punto medio de los mínimos y máximos en X, Y y Z de todos sus vértices. Si _points está vacío no hace nada.
```

<span style="color: green;">Obj::move_to_center(&mut self)</span>
```
Desplaza cada vértice de _points restando las coordenadas de _center, centrando así el objeto en el origen.
```

<span style="color: green;">Obj::write_me(&self)</span>
```
Imprime por consola los puntos del objeto con sus coordenadas y los índices de caras agrupados de tres en tres.
```

<br>
<br>

## <span style="color: yellow;">src/sdl2.rs</span>
<div style="color: blue;">

SDL2 es una librería para conectarse con el sistema operativo y ejecutar funciones de apertura de ventanas, eventos, etc. Aquí se capturan los eventos como cierre de ventana, pulsaciones de teclas, ratón, redimensionado, etc.

</div>

<span style="color: green;">pub fn events_sdl2(vulkan: &mut VulkanApi, scop_state: &mut ScopState) -> bool</span>
```
Recorre los eventos pendientes del event_pump de VulkanApi. En SDL_QUIT devuelve false. En WindowEvent::Resized actualiza vulkan.width y vulkan.height, activa require_swapchain_recreate y sale del bucle. En KeyDown ajusta cam_z con W (-0.01), S (+0.01) o lo reinicia a 2.0 con F. Devuelve true en el resto de casos.
```

<!-- ========================================== -->
<!--              BLOQUE: VULKAN_API            -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">INICIALIZACIÓN, RUN Y DESTRUCCIÓN DE VULKAN</h1>

## <span style="color: yellow;">src/vulkan_api.rs</span>

<div style="color: blue;">

Es una estructura enorme, con muchos parámetros en donde meteremos las variables y estructuras necesarias para inicializar Vulkan, correr la aplicación o liberarla. Usa los crates ash (equivalente a Volk) y vk-mem (VMA).

</div>

Declara las constantes `VULKAN_VERSION` (API 1.3), `MAX_FRAMES_IN_FLIGHT` (2), `SWAP_CHAIN_IN_FORMAT` (B8G8R8A8_SRGB) y `DEPTH_FORMAT` (D32_SFLOAT). Define el struct `FrameResources` con `command_pool`, `command_buffer` e `image_adquired_semaphore` (todos `Option`), y el struct `VulkanApi` con todos los recursos de SDL, Vulkan, swapchain, pipeline, shaders y sincronización.

<span style="color: green;">FrameResources::new() -> Self</span>
```
Crea una instancia de FrameResources con command_pool, command_buffer e image_adquired_semaphore a None.
```

<span style="color: green;">VulkanApi::compute_wait_value(signal_value: u64) -> u64</span>
```
Calcula el valor de espera del timeline semaphore restando saturantemente MAX_FRAMES_IN_FLIGHT a signal_value.
```

<span style="color: green;">VulkanApi::new() -> Self</span>
```
Crea la estructura VulkanApi con todos los campos a None, width 1280, height 720, vertex_count 0, running false, frame_index 0, gfx_queue_fam_idx u32::MAX, next_signal_value 1 y dos FrameResources inicializados con std::array::from_fn.
```

<span style="color: green;">VulkanApi::show_error(&self, error_message: &str)</span>
```
Muestra un cuadro de diálogo de error de SDL con el título "Error" y el mensaje recibido usando sdl2::messagebox::show_simple_message_box sobre la ventana actual.
```

<span style="color: green;">pub fn initialize(&mut self, obj3d: Obj) -> bool</span>
```
Inicializa SDL2, crea el subsistema de vídeo y la ventana con las opciones vulkan, resizable y position_centered de dimensiones width x height. Si falla la ventana o el vídeo muestra el error y devuelve false. Crea el event_pump, guarda el contexto SDL y llama a initialize_vulkan(obj3d), devolviendo false si falla.
```

<span style="color: green;">fn initialize_vulkan(&mut self, obj3d: Obj) -> bool</span>
```
Llama en orden a create_vulkan_instance, create_surface, find_physical_device, find_graphics_queue, create_device, initialize_vma, create_vertex_buffer, create_swapchain, create_shaders, create_graphics_pipeline, create_sync_resources y create_command_buffers. Ante cualquier fallo muestra el error correspondiente y devuelve false.
```

<span style="color: green;">fn create_vulkan_instance(&mut self) -> bool</span>
```
Carga la entrada de Vulkan con ash::Entry::load (equivalente a volkInitialize), crea la ApplicationInfo con versión 1.3, obtiene las extensiones de instancia de la ventana SDL, las convierte a CString y sus punteros, y llama a create_instance. Guarda la instancia en vulkan_instance y la entrada en vulkan_entry.
```

<span style="color: green;">fn create_surface(&mut self) -> bool</span>
```
Obtiene la ventana SDL y llama a vulkan_create_surface pasando el handle de la instancia como usize. Convierte el resultado a SurfaceKHR y lo guarda en surface.
```

<span style="color: green;">fn find_physical_device(&mut self) -> Option<PhysicalDevice></span>
```
Enumera las GPUs disponibles con enumerate_physical_devices y elige por defecto la primera. Recorre las propiedades de cada dispositivo y prefiere una VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU si la encuentra. Devuelve el dispositivo elegido o None.
```

<span style="color: green;">fn find_graphics_queue(&mut self) -> bool</span>
```
Obtiene las propiedades de las familias de queues con get_physical_device_queue_family_properties2. Crea el loader de surface y recorre las familias comprobando soporte de presentación con get_physical_device_surface_support y el bit VK_QUEUE_GRAPHICS_BIT. Guarda el índice de la primera válida en gfx_queue_fam_idx y devuelve true; si no encuentra ninguna, guarda el surface_loader y devuelve false.
```

<span style="color: green;">fn create_device(&mut self, physical_device: Option<PhysicalDevice>) -> bool</span>
```
Comprueba que haya dispositivo físico. Prepara DeviceQueueCreateInfo con prioridad 1.0 y gfx_queue_fam_idx. Consulta las features disponibles (Vulkan 1.2 y 1.3) y exige dynamic_rendering, synchronization2 y timeline_semaphore. Crea el dispositivo lógico habilitando la extensión de swapchain, obtiene la cola con get_device_queue y la guarda en gfx_queue.
```

<span style="color: green;">fn initialize_vma(&mut self) -> bool</span>
```
Crea vk_mem::AllocatorCreateInfo con instancia, dispositivo y dispositivo físico, y activa BUFFER_DEVICE_ADDRESS. Llama a vk_mem::Allocator::new y guarda el allocator en vma_allocator.
```

<span style="color: green;">fn create_vertex_buffer(&mut self, obj3d: Obj) -> bool</span>
```
Obtiene points e indexes del Obj y falla si alguno está vacío. Construye un Vec<Vect3> recorriendo los índices de _polygon_indexes y buscando cada vértice en el mapa (índice - 1), incrementando vertex_count. Crea un VkBuffer con VMA en modo Auto, acceso HOST_ACCESS_SEQUENTIAL_WRITE y MAPPED, de tamaño sizeof(Vect3) * indexes.len(). Copia los vértices con copy_nonoverlapping al mapped_data y hace flush_allocation. Guarda vertex_buffer y vertex_allocation.
```

<span style="color: green;">fn create_swapchain(&mut self, width: u32, height: u32) -> bool</span>
```
Guarda swapchain_width y swapchain_height, consulta las capacidades de la surface, y crea el swapchain con B8G8R8A8_SRGB, color space SRGB_NONLINEAR, extensión width x height, una capa y present mode FIFO. Obtiene las imágenes, crea sus VkImageView 2D de color y un semáforo render_complete por imagen. Crea la imagen de profundidad D32_SFLOAT con VMA y su VkImageView para el Z-buffer.
```

<span style="color: green;">fn create_shaders(&mut self) -> bool</span>
```
Abre los shaders compilados "src/shaders/vert.spv" y "src/shaders/frag.spv", los lee con ash::util::read_spv y crea los ShaderModule con create_shader_module. Guarda vert_shader y frag_shader.
```

<span style="color: green;">fn create_graphics_pipeline(&mut self) -> Option<Pipeline></span>
```
Crea un push constant de 16 floats (matriz MVP) para el vertex shader y el pipeline layout. Define las etapas de shader con vert_shader y frag_shader, la entrada de vértices (binding 0, stride sizeof(Vect3), atributo 0 R32G32B32_SFLOAT), topología TRIANGLE_LIST, depth test/write con COMPARE_OP_LESS, viewport/scissor dinámicos, rasterizado FILL con cull BACK y front face CLOCKWISE, sin multisampling y blending desactivado. Configura PipelineRenderingCreateInfo con swapchain y depth format y crea el pipeline con create_graphics_pipelines.
```

<span style="color: green;">fn create_sync_resources(&mut self) -> bool</span>
```
Crea el timeline_semaphore con SemaphoreType::TIMELINE e initial_value 0. Recorre frame_resources creando un semáforo binario image_adquired_semaphore por cada frame en vuelo.
```

<span style="color: green;">fn create_command_buffers(&mut self) -> bool</span>
```
Por cada FrameResources crea un VkCommandPool asociado a gfx_queue_fam_idx y asigna un VkCommandBuffer primario con allocate_command_buffers. Devuelve false y muestra el error si falla alguno.
```

<span style="color: green;">pub fn run(&mut self, scop_state: &mut ScopState)</span>
```
Pone running a true y entra en un bucle mientras running siga activo. En cada iteración llama a events_sdl2; si devuelve false pone running a false y sale. Después llama a render(scop_state).
```

<span style="color: green;">fn render(&mut self, scop_state: &mut ScopState)</span>
```
Si require_swapchain_recreate está activo y la ventana no está minimizada, espera con device_wait_idle, destruye y recrea el swapchain. Calcula frame_res_index con frame_index % MAX_FRAMES_IN_FLIGHT, obtiene signal_value y wait_value, espera el timeline semaphore si wait_value > 0 y resetea el command pool. Adquiere una imagen con acquire_next_image (gestionando SUBOPTIMAL y OUT_OF_DATE), comienza el command buffer y aplica barreras de layout a color y profundidad. Inicia el rendering dinámico, configura viewport y scissor, enlaza pipeline y vertex buffer, envía la matriz MVP con get_vertical_matrix y cmd_push_constants y dibuja con cmd_draw(vertex_count). Termina con cmd_end_rendering y barrera a PRESENT_SRC_KHR, envía los comandos con queue_submit2 usando los semáforos de adquisición, render completo y timeline (incrementando next_signal_value tras el submit) y presenta la imagen con queue_present.
```

<span style="color: green;">fn destroy_swapchain(&mut self)</span>
```
Destruye todos los image views del swapchain y limpia el vector, destruye los semáforos render_complete y limpia el vector, destruye el swapchain si existe y lo pone a None. También destruye el image view de profundidad y la imagen de profundidad con vma_destroy_image.
```

<span style="color: green;">pub fn shutdown(&mut self)</span>
```
Espera a que la GPU esté inactiva con device_wait_idle si hay device. Destruye timeline_semaphore, semáforos de adquisición por frame y command pools. Destruye pipeline_layout, pipeline, vert_shader y frag_shader. Llama a destroy_swapchain. Destruye el vertex buffer y el allocator de VMA, el dispositivo lógico, la surface y la instancia, y por último libera la ventana, el event_pump y el contexto SDL.
```

<!-- ========================================== -->
<!--              BLOQUE: MATEMÁTICAS           -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">Matemáticas con vectores y matrices</h1>

## <span style="color: yellow;">src/vect3.rs</span>

<div style="color: blue;">

Definición de un punto en 3D con su X, Y, Z y las operaciones con ellos. Deriva Copy y Clone.

</div>

<span style="color: green;">Vect3::new(x: f32, y: f32, z: f32) -> Self</span>
```
Constructor de Vect3 que inicializa x, y y z con los valores recibidos.
```

<span style="color: green;">Vect3::x(&self) -> f32</span>
```
Devuelve el valor de la coordenada x.
```

<span style="color: green;">Vect3::y(&self) -> f32</span>
```
Devuelve el valor de la coordenada y.
```

<span style="color: green;">Vect3::z(&self) -> f32</span>
```
Devuelve el valor de la coordenada z.
```

<span style="color: green;">Vect3::set_x(&mut self, num: f32)</span>
```
Asigna el valor num a la coordenada x.
```

<span style="color: green;">Vect3::set_y(&mut self, num: f32)</span>
```
Asigna el valor num a la coordenada y.
```

<span style="color: green;">Vect3::set_z(&mut self, num: f32)</span>
```
Asigna el valor num a la coordenada z.
```

<span style="color: green;">impl Add for Vect3</span>
```
Suma componente a componente self con other y devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">impl AddAssign for Vect3</span>
```
Suma componente a componente other sobre self.
```

<span style="color: green;">impl Sub for Vect3</span>
```
Resta componente a componente other a self y devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">impl SubAssign for Vect3</span>
```
Resta componente a componente other sobre self.
```

<span style="color: green;">impl Mul<Vect3> for f32</span>
```
Multiplica cada componente de other por el escalar self. Permite el producto escalar por vector con el escalar a la izquierda.
```

<span style="color: green;">impl Mul<f32> for Vect3</span>
```
Multiplica cada componente de self por el escalar n. Devuelve un nuevo Vect3 con el resultado.
```

<span style="color: green;">impl MulAssign<f32> for Vect3</span>
```
Multiplica cada componente de self por el escalar n.
```

<span style="color: green;">impl Div<f32> for Vect3</span>
```
Divide cada componente de self entre n. Si n es 0.0 devuelve una copia de self sin modificar.
```

<span style="color: green;">impl DivAssign<f32> for Vect3</span>
```
Divide cada componente de self entre n. Si n es 0.0 no modifica el vector.
```

<span style="color: green;">Vect3::print(&self)</span>
```
Imprime por consola las coordenadas x, y y z del vector.
```

<br>
<br>

## <span style="color: yellow;">src/matrix.rs</span>

<div style="color: blue;">

Las matrices necesarias son de 4x4, pero está diseñado el código con const generics para aceptar cualquier tipo de matriz ROWS x COLS. Se tratan como una struct con sus operaciones de multiplicación entre matrices.

</div>

declara `pub struct Matrix<const ROWS: usize, const COLS: usize>` con un array bidimensional `[[f32; COLS]; ROWS]`. Deriva Copy y Clone.

<span style="color: green;">Matrix::new() -> Self</span>
```
Constructor por defecto de Matrix. Inicializa todos los elementos de la matriz a 0.0.
```

<span style="color: green;">Matrix::new_from_matrix(m: &Matrix<ROWS, COLS>) -> Self</span>
```
Constructor que copia la matriz interna de m.
```

<span style="color: green;">Matrix<4, 4>::new_4x4() -> Self</span>
```
Crea una matriz 4x4 constante predefinida con la identidad, para mejor rendimiento en SCOP.
```

<span style="color: green;">Matrix::get_matrix(&self) -> [[f32; COLS]; ROWS]</span>
```
Devuelve una copia del array de elementos de la matriz en orden horizontal.
```

<span style="color: green;">Matrix::get_vertical_matrix(&self) -> [[f32; ROWS]; COLS]</span>
```
Devuelve una copia del array de elementos de la matriz recorrido por columnas, es decir, en orden vertical.
```

<span style="color: green;">Matrix::set_matrix(&mut self, row: usize, col: usize, num: f32)</span>
```
Asigna el valor num a la posición (row, col) de la matriz.
```

<span style="color: green;">Matrix::set_identity(&mut self)</span>
```
Convierte la matriz en una matriz identidad, poniendo 1.0 en la diagonal y 0.0 en el resto.
```

<span style="color: green;">impl Mul<&Matrix<COLS, OTHER_COLS>> for &Matrix<ROWS, COLS></span>
```
Multiplica la matriz actual por la matriz m y devuelve una nueva Matrix de dimensiones ROWS x OTHER_COLS con el producto calculado.
```

<span style="color: green;">Matrix::print(&self)</span>
```
Imprime por consola todos los elementos de la matriz por filas separados por espacios.
```

<br>
<br>

## <span style="color: yellow;">src/mvp.rs</span>
<div style="color: blue;">

Aquí se calculan las matrices de Rotación, Traslación y Escala, como la de proyección (cámara) y la composición final MVP.

</div>

<span style="color: green;">pub fn translation_matrix(_t: f32) -> Matrix<4,4></span>
```
Crea una matriz de traslación 4x4 identidad con un desplazamiento fijo de 0.5f en la posición (2, 3). El parámetro _t no se utiliza.
```

<span style="color: green;">pub fn rotation_matrix(angle: f32) -> Matrix<4,4></span>
```
Crea una matriz de rotación 4x4 alrededor del eje Y usando cos(angle) y sin(angle). Mantiene la identidad en las demás componentes.
```

<span style="color: green;">pub fn scale_matrix(s: f32) -> Matrix<4,4></span>
```
Crea una matriz de escalado 4x4 identidad con el factor s aplicado en la diagonal (0, 0), (1, 1) y (2, 2).
```

<span style="color: green;">pub fn translation_view(scop_state: &mut ScopState) -> Matrix<4, 4></span>
```
Crea una matriz de vista 4x4 identidad con la traslación en (2, 3) igual a scop_state.get_camz().
```

<span style="color: green;">pub fn persp(size: (u32, u32), _scop_state: &mut ScopState) -> Matrix<4,4></span>
```
Construye una matriz de proyección en perspectiva 4x4 usando un FOV de 45 grados, el aspect ratio de size (ancho/alto), near 0.1f y far 100.0f. Ajusta el eje Y con -f por Vulkan y el resto de componentes de la proyección.
```

<span style="color: green;">pub fn calculate_mvp(size: (u32, u32), scop_state: &mut ScopState) -> Matrix<4, 4></span>
```
Calcula el tiempo transcurrido desde start_time con Instant::now(), actualiza y_angle con set_y_angle y llama a grab_time. Compone Model (traslación, rotación y escala con 0.34), la vista y la perspectiva, y devuelve perspective * translation_view * ortho.
```

<!-- ========================================== -->
<!--              BLOQUE: SHADERS Y MAKEFILE    -->
<!-- ========================================== -->
<br>
<br>
<br>

<h1 align="center" style="color: cyan;">Shaders y construcción</h1>

## <span style="color: yellow;">src/shaders/shader.vert</span>
<div style="color: blue;">

Shader de vértices en GLSL 460. Recibe la posición del vértice por el location 0 y la matriz mvp por push_constant, calcula gl_Position y pasa la posición al shader de fragmentos por el location 0. Incluye comentarios sobre cómo compilarlo con glslc y sobre las versiones anteriores.

</div>

```
#version 460
layout(location = 0) in vec3 inPosition;
layout(push_constant) uniform Push { mat4 mvp; } push;
layout (location = 0) out vec3 outPos;
void main() {
    gl_Position = push.mvp * vec4(inPosition, 1.0);
    outPos = inPosition;
}
```

## <span style="color: yellow;">src/shaders/shader.frag</span>
<div style="color: blue;">

Shader de fragmentos en GLSL 460. Recibe la posición interpolada por el location 0 y calcula una normal mediante las derivadas dFdx y dFdy, normalize(cross(dx, dy)), convirtiéndola al rango 0.0-1.0 para colorear cada cara. Incluye alternativas comentadas para colorear por gl_PrimitiveID.

</div>

```
#version 460
layout(location = 0) in vec3 inPos;
layout(location = 0) out vec4 fragColor;
void main()
{
    vec3 dx = dFdx(inPos);
    vec3 dy = dFdy(inPos);
    vec3 normal = normalize(cross(dx, dy));
    normal = normal * 0.5 + 0.5;
    fragColor = vec4(normal, 1.0);
}
```

## <span style="color: yellow;">Makefile</span>
<div style="color: blue;">

Define el nombre del ejecutable (`scop`), la marca de compilación (`.scop`) y genera automáticamente el contenido de Cargo.toml con las dependencias ash, vk-mem y sdl2 (feature por defecto) y el perfil dev con debug = 2.

</div>

- `all`: genera Cargo.toml si no existe, ejecuta `cargo build`, mueve el binario `target/debug/vulkan_rust` a `./scop` y crea la marca `.scop`.
- `clean`: ejecuta `cargo clean` si existe Cargo.toml.
- `fclean`: ejecuta `clean` y elimina `scop`, `Cargo.lock`, `Cargo.toml`, `.scop` y `target`.
- `re`: ejecuta `fclean` y después `all`.
