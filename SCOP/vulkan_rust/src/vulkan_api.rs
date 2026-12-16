/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   vulkan_api.rs                                      :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/09/14 20:36:28 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 10:53:31 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*To communicate with Vulkan SDK in C, we use ash crate. All information:
	https://docs.rs/ash/latest/ash/
	All depending on Instances, Entry (way of volk in Rust) and Device
	can be found at:
		https://docs.rs/ash/latest/ash/struct.Instance.html
		https://docs.rs/ash/latest/ash/struct.Entry.html
		https://docs.rs/ash/latest/ash/struct.Device.html

	As a norm. All funcions of KHR are separated from ash here (ash::khr):
		https://docs.rs/ash/latest/ash/khr/index.html
	BUT all structures or objects of KHR are separated here (ash:vk):
		https://docs.rs/ash/latest/ash/vk/index.html

	vma is present in Crate vk_mem:
		https://docs.rs/vk-mem/latest/vk_mem/
*/


use ash::vk::*; //for short calls of defines and enums
use ash::khr::*;
use sdl2::video::Window;
use ash::Entry; //parte del volk
use	crate::Obj;
use crate::Vect3;
use crate::Matrix;
use crate::ScopState;
use vulkan_rust::mvp::calculate_mvp;
use vk_mem::Alloc;

pub const VULKAN_VERSION: u32 = API_VERSION_1_3;
pub const MAX_FRAMES_IN_FLIGHT: usize = 2;
pub const SWAP_CHAIN_IN_FORMAT: Format = Format::B8G8R8A8_SRGB;
pub const DEPTH_FORMAT: Format = Format::D32_SFLOAT;

pub struct FrameResources{
	pub command_pool: 				Option<CommandPool>,
	pub command_buffer:				Option<CommandBuffer>,
	pub image_adquired_semaphore:	Option<Semaphore>,
}
pub struct VulkanApi{
	sdl_context:				Option<sdl2::Sdl>,
	window:						Option<Window>,
	event_pump:					Option<sdl2::EventPump>,
	width:						u32,
	height:						u32,
	vertex_count: 				u32,
	running:					bool,
	frame_index:				u32,
	next_signal_value:			u32,
	
	//vulkan core
	vulkan_instance:			Option<ash::Instance>,
	physical_device:			Option<PhysicalDevice>,
	device:						Option<ash::Device>,
	surface:					Option<SurfaceKHR>,
	surface_loader:				Option<ash::khr::surface::Instance>,
	vma_allocator:				Option<vk_mem::Allocator>,
	vulkan_entry:				Option<ash::Entry>,
	vertex_buffer:				Option<ash::vk::Buffer>,
	vertex_allocation:			Option<vk_mem::Allocation>,
	
	//queue related
	gfx_queue_fam_idx:			u32,
	gfx_queue:					Option<Queue>,

	//swapchain related
	swapchain:					Option<SwapchainKHR>,
	swapchain_loader:			Option<ash::khr::swapchain::Device>,
	swapchain_images:			Vec<Image>,
	swapchain_image_views:		Vec<ImageView>,
	render_complete_semaphores:	Vec<Semaphore>,
	require_swapchain_recreate:	bool,
	swapchain_width:			u32,
	swapchain_height:			u32,
	
	depth_image:				Option<Image>,
	depth_image_view:			Option<ImageView>,
	depth_image_allocation:		Option<vk_mem::Allocation>,
	
	//graphics pipeline related
	pipeline_layout:			Option<PipelineLayout>,
	pipeline:					Option<Pipeline>,

	//shader resources
	vert_shader:				Option<ShaderModule>,
	frag_shader:				Option<ShaderModule>,
	
	//frame and synchronization resources
	timeline_semaphore:			Option<Semaphore>,
	frame_resources:			[FrameResources; MAX_FRAMES_IN_FLIGHT],		
}

impl FrameResources {
	fn new() -> Self {
		Self {
			command_pool: 				None,
			command_buffer:				None,
			image_adquired_semaphore:	None,
		}
	}
}

/*Compute_wait_value is new from C++ problem is that 
it starts sycronization different from c++ so a black
screen was showed. Here explanation in spanish:


En C++ del tutorial se usa un Timeline Semaphore para evitar que la CPU reutilice
un frame antes de que la GPU haya terminado con él. La idea es muy simple:
“cada frame tiene un valor de señalización”, y la CPU solo puede volver a trabajar
con ese frame cuando la GPU ya ha pasado el valor esperado.

La estructura se compone de dos cosas:
- frameResIndex: el “cajón” o slot de frame que vamos a usar (0 o 1)
- signalValue: el valor actual que vamos a enviar a la GPU cuando terminemos el frame

En el tutorial se hace esto:

    const uint32_t frameResIndex = frameIndex++ % MaxFramesInFlight;
    const uint64_t signalValue = nextSignalValue++;
    const uint64_t waitValue = signalValue - MaxFramesInFlight;

Eso significa:
- cada frame nuevo obtiene un número mayor
- la CPU espera a que la GPU haya alcanzado el valor del frame anterior
- así evita escribir sobre recursos todavía en uso

Y luego:

    VkSemaphoreWaitInfo waitInfo {
        .pSemaphores = &timelineSemaphore,
        .pValues = &waitValue
    };
    vkWaitSemaphores(device, &waitInfo, UINT64_MAX);

Esto hace que la CPU espere hasta que el timeline semaphore alcance ese valor.
Si la GPU todavía está dibujando el frame anterior, la CPU se queda bloqueada
hasta que termine. De ese modo no se reutiliza el mismo command buffer ni
el mismo slot de frame antes de tiempo.

En Rust, el patrón equivalente es el mismo, pero la clave está en que:
- el valor inicial del timeline semaphore debe ser coherente con la secuencia
- el valor de waitValue debe ser calculado siempre a partir del signalValue
- y next_signal_value no puede empezar “desfasado” respecto a ese sistema

Si arrancas con un valor inicial incorrecto o con una resta que no coincide
con la lógica del contador, la CPU queda esperando un valor que la GPU nunca
va a señalar, y aunque el programa “se mueva”, el render puede seguir vivo
pero sin producir imagen útil. Eso se ve como una ventana negra o un frame
que nunca llega a mostrarse.

Por eso el equivalente Rust de:
    signalValue = nextSignalValue++;
    waitValue = signalValue - MaxFramesInFlight;

no es solo un “++” o un “+= 1”; es todo el sistema de sincronización:
contador + semáforo + valor inicial + waitValue.

En resumen:
este bloque no está “de más”, es la parte que evita:
- escribir sobre un frame que aún está siendo renderizado
- presentar imágenes inconsistentes
- mezclar frames de la GPU con la CPU

Es la pieza que hace que el render sea seguro, estable y visible.

*/

impl VulkanApi{
	fn compute_wait_value(signal_value: u64) -> u64 {
		signal_value.saturating_sub(MAX_FRAMES_IN_FLIGHT as u64)
	}

	pub fn new() -> Self{
		Self {
			sdl_context:				None,
			window:						None,
			event_pump:					None,
			width: 						1280,
			height:						720,
			vertex_count:				0,
			running:					false,
			frame_index:				0,
			next_signal_value:			1,
			vulkan_instance:			None,
			physical_device:			None,
			device:						None,
			surface:					None,
			surface_loader:				None,
			vma_allocator:				None,
			vulkan_entry:				None,
			vertex_buffer:				None,
			vertex_allocation:			None,
			gfx_queue_fam_idx:			u32::MAX,
			gfx_queue:					None,
			swapchain:					None,
			swapchain_loader:			None,
			swapchain_images:			Vec::<Image>::new(),
			swapchain_image_views:		Vec::<ImageView>::new(),
			render_complete_semaphores:	Vec::<Semaphore>::new(),
			require_swapchain_recreate:	false,
			swapchain_width:			0,
			swapchain_height:			0,
			depth_image:				None,
			depth_image_view:			None,
			depth_image_allocation:		None,
			pipeline_layout:			None,
			pipeline:					None,
			vert_shader:				None,
			frag_shader:				None,
			timeline_semaphore:			None,
			frame_resources:			std::array::from_fn(|_| FrameResources::new()), //from_fn obtain size of array and closure fills it with separate instances		
		}
	}
}

/*	######################################################### 
 	#################### INITIALIZATION #####################
	#########################################################	
*/
impl VulkanApi {
	fn show_error(&self, error_message: &str ) {
		let _ = sdl2::messagebox::show_simple_message_box(
			sdl2::messagebox::MessageBoxFlag::ERROR,
			"Error",
			error_message,
			&self.window);
	}

	pub fn initialize(&mut self, obj3d: Obj) -> bool {
		if let Ok(sdl_init) = sdl2::init() {
			if let Ok(video_subsystem) = sdl_init.video() {
				match video_subsystem.window("Vulkan Rust", self.width, self.height).position_centered().vulkan().resizable().build() {
					Ok(sdl_window) => { 
						self.window = Some(sdl_window);
					}
					Err(_) => {
						self.show_error("Error creating window");
						return false;
					} 
				}
			} else {
				self.show_error("Error creating window. No video");
				return false;
			}

			let Ok(event_pump) = sdl_init.event_pump() else { 
				self.show_error("Error creating event pump");
				return false;
			};
			self.event_pump = Some(event_pump); //for run() check events.
			self.sdl_context = Some(sdl_init);
			
		} else {
			self.show_error("Error creating window. No SDL2 init");
			return false;
		}

		if !self.initialize_vulkan(obj3d) {
			return false;
		}
		true
	}
}

impl VulkanApi {
	fn initialize_vulkan(&mut self, obj3d: Obj) -> bool {
		if !self.create_vulkan_instance() {
			self.show_error("Couldn't create a vulkan instance");
			return false;
		}

		if !self.create_surface() {
			self.show_error("Couldn't create window surface");
			return false;
		}
		
		let Some(device) = self.find_physical_device() else {
			self.show_error("Unable to find an appropriate physical device");
			return false;
		};
		self.physical_device = Some(device);

		if !self.find_graphics_queue(){
			self.show_error("Unable to find a compatible graphics queue");
			return false;
		}

		if !self.create_device(self.physical_device){
			self.show_error("Couldn't create the logical GPU device");
			return false;
		}
	
		if !self.initialize_vma(){
			self.show_error("Unable to create Vulkan Memory Allocator");
			return false;
		}

		if !self.create_vertex_buffer(obj3d){
			self.show_error("Unable to create Vertex Buffer");
			return false;
		}
	
		if !self.create_swapchain(self.width, self.height){
			self.show_error("Unable to create swapchain");
			return false;
		}

		if !self.create_shaders(){
			self.show_error("Error creating shader modules");
			return false;
		}

		let Some(pipeline) = self.create_graphics_pipeline() else {
			self.show_error("Unable to initialize the graphics pipeline");
			return false;
		};
		self.pipeline = Some(pipeline);

		if !self.create_sync_resources() {
			self.show_error("Couldn't create the sync related resources");
			return false;
		}

		if !self.create_command_buffers() {
			self.show_error("Couldn't create command buffer objects");
			return false;
		}
		true
	}

	fn create_vulkan_instance(&mut self) -> bool {
		let app_info;
		let inst_create_info;
		let vulkan_functions_table;
		let mut sdl_extensions_cstring = Vec::new();
		let mut sdl_extensions_pointers = Vec::new();
		
		/*volk is not necesary in Rust as it implements Entry, Instance and Device from 'ash'
		 The info is filled with .default() because sType can be unsafe so it fills for you */
		if let Ok(aux) = unsafe { Entry::load() } {
			let application_name = std::ffi::CStr::from_bytes_with_nul(b"Scop\0").unwrap(); //en Rust 1.75
			app_info = ApplicationInfo::default()
				.application_name(application_name) //in Rust 1.77 it would be .application_name(c"Scop") to end with \0
				.api_version(VULKAN_VERSION);
			vulkan_functions_table = aux;
		} else {
			return false;
		}

		/*vulkan_instance_extensions -> Result<Vec<&'static str>, String>
			enabled_extension_names(vector) needs Cstrings (ended with \0) BUT the
			vulkan struct because it is in C, needs pointers, so:
			1. we convert all the Vec<&'static str> that is a fat pointer into CStrings
				that adds the \0.
			2. Then we convert all of the elements into pointers.

			Rest of data is filled from the .default() method.	*/
		if let Some(window) = &self.window{
			match window.vulkan_instance_extensions(){
				Ok(sdl_extensions) => {
					for i in sdl_extensions {
						if let Ok(c_str) = std::ffi::CString::new(i) {
							sdl_extensions_cstring.push(c_str);	
						} else { 
							return false;
						}
					}
					for i in &sdl_extensions_cstring {
						sdl_extensions_pointers.push(i.as_ptr())
					}
					
					inst_create_info = InstanceCreateInfo::default()
					.application_info(&app_info)
					.enabled_extension_names(&sdl_extensions_pointers);
				}
				Err(_) => {
					return false;
				}
			}
		} else {
			return false;
		}

		
		if let Ok(aux) = unsafe { vulkan_functions_table.create_instance(&inst_create_info, None) } {
			self.vulkan_instance = Some(aux);
			self.vulkan_entry = Some(vulkan_functions_table);
		} else {
				return false;
		}
		true
	}

    /* vulkan_create_surface(&self, instance: VkInstance) -> Result<VkSurfaceKHR, String>
        problem is that it communicates with sdl2 that is internally a handle of usize. So have to 
        convert the window to usize with handle().as_raw(), and then go back to compose again from 
        that handle to the SurfaceKHR object 
        blocks let-else works as if let Some(...) but not make piramid of doom*/
    fn create_surface(&mut self) -> bool {
		let Some(v_instance) = &self.vulkan_instance else { return false; };
        let Some(win) = &self.window else { return false; };
        let Ok(aux) = win.vulkan_create_surface(v_instance.handle().as_raw() as usize) else { return false; };
		
        self.surface = Some(SurfaceKHR::from_raw(aux));
		true
	}

	
	/*enumerate_physical_devices(&self) -> VkResult<Vec<PhysicalDevice>> */
	fn find_physical_device(&mut self) -> Option<PhysicalDevice> {
		let Some(instance) = &self.vulkan_instance else { return None; };
		let Ok(physical_devices) = (unsafe {instance.enumerate_physical_devices()}) else { return None;};
		if physical_devices.len() > 0 {
			let mut device = physical_devices[0]; 
			for idevice in physical_devices {
				let props = unsafe { instance.get_physical_device_properties(idevice) }; //props = PhysicalDeviceProperties
				if props.device_type == PhysicalDeviceType::DISCRETE_GPU {
					device = idevice;
					break;
				}
			}
			return Some(device);
		}
		None
	}

	
	/*pub unsafe fn get_physical_device_queue_family_properties2(
    &self,
    physical_device: PhysicalDevice,
    out: &mut [QueueFamilyProperties2<'_>],) 
		in C++ all Vulkan Functions all load globally. In Rust no. So when we need KHR ones
		those are surface ones, so we need to create a loader from surface to access them.*/
	fn find_graphics_queue(&mut self) -> bool {
		let Some(instance) = &self.vulkan_instance else { return false; };
		let Some(device) = &self.physical_device else { return false;};
		let num_queue_families: usize;
		
		//need a portion of vector with number of queue_families that exist for function vector pusher.
		unsafe {num_queue_families = instance.get_physical_device_queue_family_properties2_len(*device) }; 
		let mut queue_props = vec![QueueFamilyProperties2::default(); num_queue_families];
		unsafe { instance.get_physical_device_queue_family_properties2(*device, &mut queue_props) };

		//no use of SurfaceKHR because is the data. We need the function, that is the Entry.
		let Some(khr_functions) = &self.vulkan_entry else { return false; };
		let Some(surface) = &self.surface else { return false; };
		let surface_loader = surface::Instance::new(khr_functions, instance);

		//get_physical_device_surface_support(&self, physical_device: PhysicalDevice, queue_family_index: u32, surface: SurfaceKHR,) -> VkResult<bool>
		for family_idx in 0..num_queue_families{
			let Ok(push_to_screen_flag) = (unsafe {surface_loader.get_physical_device_surface_support(*device, family_idx as u32, *surface)}) else { continue; }; 
			
			//dont do bitwise operations here in rust. Use contains(GRAPHICS)
			let props = &queue_props[family_idx];
			let draw_flag = props.queue_family_properties.queue_flags.contains(QueueFlags::GRAPHICS);

			if push_to_screen_flag && draw_flag == true {
				self.gfx_queue_fam_idx = family_idx as u32;
				return true;
			}
		}

		self.surface_loader = Some(surface_loader);
		false
	}

	fn create_device(&mut self, physical_device: Option::<PhysicalDevice>) -> bool {
		if physical_device == None {
			return false;
		}
		let dev = physical_device.unwrap();
		let queue_priority: f32 = 1.0;
        let binding = [queue_priority]; //need to extend lifetime
		let gfx_queue_info = DeviceQueueCreateInfo::default()
			.queue_family_index(self.gfx_queue_fam_idx)
			.queue_priorities(&binding); //queueCount picks from this.

		// query suppoted features.
        //NOTA: INCLUIR 14 SI SE INSTALA
        let mut supported_features13 = PhysicalDeviceVulkan13Features::default();
		let mut supported_features12 = PhysicalDeviceVulkan12Features::default();
		let mut supported_features = PhysicalDeviceFeatures2::default()
			.push_next(&mut supported_features13)
			.push_next(&mut supported_features12); //order: features-12-13.
        let Some(instance) = &self.vulkan_instance else { return false;};
        unsafe { instance.get_physical_device_features2(dev, &mut supported_features) };

        // check if what we need is supported
        if supported_features13.dynamic_rendering == 0 || supported_features13.synchronization2 == 0 ||
            supported_features12.timeline_semaphore == 0{
                self.show_error("Physical device doesn't meet the feature requirements");
                return false;
        }

        // produce a separate features struct chain for device creation
        let mut features13 = PhysicalDeviceVulkan13Features::default()
            .synchronization2(true).dynamic_rendering(true);
        let mut features12 = PhysicalDeviceVulkan12Features::default()
            .timeline_semaphore(true);
        let mut features = PhysicalDeviceFeatures2::default()
            .push_next(&mut features13)
            .push_next(&mut features12);

        let gfxqueueinfo = [gfx_queue_info]; //lifetime
        let extensions = [swapchain::NAME.as_ptr()];
        let dev_create_info = DeviceCreateInfo::default()
            .push_next(&mut features)
            .queue_create_infos(&gfxqueueinfo)
            .enabled_extension_names(&extensions);

        let Ok(logical_device) = (unsafe { instance.create_device(dev, &dev_create_info, None)} ) else {
            return false;
        };
        self.device = Some(logical_device.clone());

        // grab the VkQueue object finally
        //gfx_queue:					Option<Queue>,
        let gfxqueue = unsafe { logical_device.get_device_queue(self.gfx_queue_fam_idx, 0)};
        if gfxqueue == Queue::null(){
            self.show_error("Couldn't get the graphics queue");
            return false;
        }
        
        self.gfx_queue = Some(gfxqueue);
		true
	}

	/*Not use ash crate, but instead, vk_mem one */
	fn initialize_vma(&mut self) -> bool{
		let Some(instance) = &self.vulkan_instance else { return false;};
		let Some(pdevice) = &self.physical_device else { return false;};
		let Some(device) = &self.device else { return false;};
		let mut vma_alloc_info = vk_mem::AllocatorCreateInfo::new(instance, device, *pdevice);
		vma_alloc_info.flags = vk_mem::AllocatorCreateFlags::BUFFER_DEVICE_ADDRESS;

		let Ok(allocator) = (unsafe{vk_mem::Allocator::new(vma_alloc_info)}) else { return false;}; 
		self.vma_allocator = Some(allocator);
		true
	}

	/* We need to create a vertex Buffer to allow copy of obj stored vertexes into GPU */
	fn create_vertex_buffer(&mut self, obj3d: Obj) -> bool{
		
		let points = obj3d.get_points();
		let indexes = obj3d.get_polygon_indexes();
		
		if points.is_empty() || indexes.is_empty() {
			self.show_error("OBJ has no vertices or faces");
			return false;
		}

		let mut vertexes: Vec<Vect3> = Vec::with_capacity(indexes.len());
		for index in indexes {

			if let Some(vertex) = points.get(&(*index as usize -1)){
				vertexes.push(*vertex);
				self.vertex_count += 1;
			} else {
				self.show_error("vertex don't exists in OBJ");
				return false;
			}
		}
	
		//Create buffer of vertexes
		let buffer_info = ash::vk::BufferCreateInfo::default()
			.size((std::mem::size_of::<Vect3>() * indexes.len()) as ash::vk::DeviceSize)
			.usage(ash::vk::BufferUsageFlags::VERTEX_BUFFER)
			.sharing_mode(ash::vk::SharingMode::EXCLUSIVE);

		let alloc_info = vk_mem::AllocationCreateInfo {
    		usage: vk_mem::MemoryUsage::Auto,
    		flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE 
        		| vk_mem::AllocationCreateFlags::MAPPED,
    	..Default::default()
		};

		if let Some(allocator) = &self.vma_allocator {
			let (vertex_buffer, vertex_allocation) = match unsafe { allocator.create_buffer(&buffer_info, &alloc_info) } {
        		Ok(result) => result,
        		Err(_) => {
            		self.show_error("failed to create vertex buffer via VMA");
            		return false;
        		}
			};
		
			let allocation_info = allocator.get_allocation_info(&vertex_allocation);

			/*copy_nonoverlapping is like memcpy. BUT latest parameter is not num
			of bytes to copy BUT num of elements to copy. */
			if !allocation_info.mapped_data.is_null() {
    		unsafe { std::ptr::copy_nonoverlapping(
						vertexes.as_ptr(),
						allocation_info.mapped_data as *mut Vect3,
						vertexes.len())}
			}
			
			if allocator.flush_allocation(&vertex_allocation, 0, ash::vk::WHOLE_SIZE as u64).is_err() {
    			self.show_error("Failed to flush vertex buffer");
	    		return false;
			}
			
			self.vertex_buffer = Some(vertex_buffer);
			self.vertex_allocation = Some(vertex_allocation);
		} else {
			self.show_error("VMA Allocator is not initialized");
			return false;
		}
		true
	}
	
	// **
	
	/*in C++ to find functions from KHR_Surface, que used Volk, but here we need
		to separate it. So we need a surface_loader variable that loads all those functions
		because they are not in basic ash instance. Same for swapchain creation*/
	fn create_swapchain(&mut self, width: u32, height: u32) -> bool{
		self.swapchain_width = width;
		self.swapchain_height = height;
		
		let Some(entry) = &self.vulkan_entry else { return false;};
		let Some(instance) = &self.vulkan_instance else { return false;};
		let Some(pdevice) = &self.physical_device else { return false;};
		let Some(device) = &self.device else { return false;};
		let Some(surface) = &self.surface else { return false;};
		
		//1.see if surface es good enough
		let surface_loader = ash::khr::surface::Instance::new(entry, instance);
		let Ok(surface_caps) = (unsafe {surface_loader.get_physical_device_surface_capabilities(*pdevice, *surface)}) else {
			self.show_error("Couldn't get the surface capabilities");
			return false;
		};
		
		//2. create swapchain
		let swapchain_create_info = ash::vk::SwapchainCreateInfoKHR::default()
			.surface(*surface)
			.min_image_count(surface_caps.min_image_count.max(3))
			.image_format(ash::vk::Format::B8G8R8A8_SRGB)
			.image_color_space(ash::vk::ColorSpaceKHR::SRGB_NONLINEAR)
			.image_extent(ash::vk::Extent2D {width: self.swapchain_width, height: self.swapchain_height })
			.image_array_layers(1)
			.image_usage(ash::vk::ImageUsageFlags::COLOR_ATTACHMENT)
			.pre_transform(ash::vk::SurfaceTransformFlagsKHR::IDENTITY)
			.composite_alpha(ash::vk::CompositeAlphaFlagsKHR::OPAQUE)
			.present_mode(ash::vk::PresentModeKHR::FIFO);
		
		
		let swapchain_loader = ash::khr::swapchain::Device::new(instance, device);
		let Ok(swapchain) = (unsafe {swapchain_loader.create_swapchain(&swapchain_create_info, None)}) else {
			self.show_error("Error creating swapchain");
			return false;
		};
		self.swapchain = Some(swapchain);
		self.swapchain_loader = Some(swapchain_loader.clone());
	
		//3.Prepare Images
		let Ok(swapchain_images) = (unsafe {swapchain_loader.get_swapchain_images(swapchain)}) else {
			return false;
		};
		self.swapchain_images = swapchain_images.clone();

		for image in swapchain_images {
			let img_view_info = ash::vk::ImageViewCreateInfo::default()
			.image(image)
			.view_type(ash::vk::ImageViewType::TYPE_2D)
			.format(ash::vk::Format::B8G8R8A8_SRGB)
			.subresource_range(ash::vk::ImageSubresourceRange {
				aspect_mask : ash::vk::ImageAspectFlags::COLOR,
				level_count : 1,
				layer_count : 1,
				..Default::default() //set base_mip_level and base_array_layer to 0
			});
			
			//swapchain_image_views:		Vec<ImageView>,
			let Ok(image_view) = (unsafe {device.create_image_view(&img_view_info, None)}) else {
				self.show_error("Error creating swapchain image view");
				return false;
			};
			self.swapchain_image_views.push(image_view);
		}
		
		//4.Semaphores.
		let num_images = self.swapchain_images.len();
		self.render_complete_semaphores.reserve(num_images);
		let semaphore_info = ash::vk::SemaphoreCreateInfo::default(); //MIRAR SI METERLO DENTRO DEL FOR
		for _ in 0..num_images{
			let Ok(semaphore) = (unsafe{device.create_semaphore(&semaphore_info, None)}) else {
				self.show_error("Error creating the render-complete semaphore");
				return false;
			}; 
			self.render_complete_semaphores.push(semaphore);	
		}

		//5.Create depth image
		let depth_create_info = ash::vk::ImageCreateInfo::default()
			.image_type(ash::vk::ImageType::TYPE_2D)
			.format(ash::vk::Format::D32_SFLOAT)
			.extent(ash::vk::Extent3D {
				width: self.swapchain_width,
				height: self.swapchain_height,
				depth: 1
			})
			.mip_levels(1)
			.array_layers(1)
			.samples(ash::vk::SampleCountFlags::TYPE_1)
			.tiling(ash::vk::ImageTiling::OPTIMAL)
			.usage(ash::vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
			.initial_layout(ash::vk::ImageLayout::UNDEFINED);

		let mut alloc_info = vk_mem::AllocationCreateInfo::default();
		alloc_info.flags = vk_mem::AllocationCreateFlags::DEDICATED_MEMORY;
		alloc_info.usage = vk_mem::MemoryUsage::Auto;

		
		let Some(allocator) = &self.vma_allocator else { return false; };
		let Ok((depth_image, depth_allocation)) = (unsafe {
			vk_mem::Alloc::create_image(allocator, &depth_create_info, &alloc_info)}) else {
			self.show_error("Error allocating depth image");
			return false;
		};

		let depth_img_view_info = ash::vk::ImageViewCreateInfo::default()
			.image(depth_image)
			.view_type(ash::vk::ImageViewType::TYPE_2D)
			.format(ash::vk::Format::D32_SFLOAT)
			.subresource_range(ash::vk::ImageSubresourceRange {
				aspect_mask: ash::vk::ImageAspectFlags::DEPTH,
				level_count: 1,
				layer_count: 1,
				..Default::default()
			});
		
		let Ok(image_depth_view) = (unsafe {device.create_image_view(&depth_img_view_info, None)}) else {
			self.show_error("Error creating depth image view");
			return false;
		};

		self.depth_image = Some(depth_image);
		self.depth_image_view = Some(image_depth_view);
		self.depth_image_allocation = Some(depth_allocation);
		true
	}

	/* Because I don't have SUDO in 42, we cannot compile in run time shaderc crate
		so I am made both shaders binary files with:

		/goinfre/jrollon-/scop_vulkan/1.3.296.0/x86_64/bin/glslc shader.vert -o vert.spv

		/goinfre/jrollon-/scop_vulkan/1.3.296.0/x86_64/bin/glslc shader.frag -o frag.spv
	
		we need to use read_spv because create_shader_module don't expect normal bytes
		&[u32] but 32bits 'words' because SPIR-V format is lined to 4 bytes. That function
		gives me the vec<u32> for me.
	*/
	fn create_shaders(&mut self) -> bool {
		//let shader_vert = "/shaders/vert.spv".to_string();
		//let shader_frag = "/shaders/frag.spv".to_string();
		let Ok(mut shader_vert) = std::fs::File::open("src/shaders/vert.spv") else {
			println!{"Cannot open vert shader file"};
			return false;
		};
		let Ok(shader_vert_vec) = ash::util::read_spv(&mut shader_vert) else {
			return false;
		};
		
		let Ok(mut shader_frag) = std::fs::File::open("src/shaders/frag.spv") else {
			println!{"Cannot open frag shader file"};
			return false;
		};
		let Ok(shader_frag_vec) = ash::util::read_spv(&mut shader_frag) else {
			return false;
		};
		
		let Some(device) = &self.device else { return false;};
		let mut vert_module_create_info = ash::vk::ShaderModuleCreateInfo::default();
		vert_module_create_info.code_size = shader_vert_vec.len() * std::mem::size_of::<u32>(); //size in bytes
		vert_module_create_info.p_code = &shader_vert_vec[0];
		
		let mut frag_module_create_info = ash::vk::ShaderModuleCreateInfo::default();
		frag_module_create_info.code_size = shader_frag_vec.len() * std::mem::size_of::<u32>();
		frag_module_create_info.p_code = &shader_frag_vec[0];
		
		let Ok(v_shader) = (unsafe {device.create_shader_module(&vert_module_create_info, None)}) else {return false;};
		let Ok(f_shader) = (unsafe {device.create_shader_module(&frag_module_create_info, None)}) else {return false;};
		
		self.vert_shader = Some(v_shader);
		self.frag_shader = Some(f_shader);

		true
	}

	fn create_graphics_pipeline(&mut self) -> Option<ash::vk::Pipeline> {
		
		//0. Create constant Screen_point = Projection × View × Model × 3D_point matrix 4x4 (16 elements)
		let push_constant_range = ash::vk::PushConstantRange{
			stage_flags: ash::vk::ShaderStageFlags::VERTEX,
			offset: 0,
			size: (std::mem::size_of::<f32>() * 16) as u32
		};
				
		//1. need to define a pipeline layout with that constant created.
		let Some(device) = &self.device else { return None;};
		let pipeline_layout_info = ash::vk::PipelineLayoutCreateInfo{
			set_layout_count: 0,
			push_constant_range_count: 1,
			p_push_constant_ranges: &push_constant_range,
			..Default::default()	
		};
		
		let Ok(pipeline_layout) = (unsafe {device.create_pipeline_layout(&pipeline_layout_info, None)}) else { 
			self.show_error("Unable to create the pipeline layout");
			return None;};
		self.pipeline_layout = Some(pipeline_layout);
		

		//2.  configure the shader stages struct.
		/* entry_point has to be ended by /0 but when we create a &str that don't end in \0
			so we can do aslo as put here in code:
			let entry_point: &str = "main\0"
			p_name: entry_point.as_ptr() as *const i8
			why i8? because it ask in vulkan i8, but &str is u8*/
		let Some(vert_shader) = &self.vert_shader else { return None;};
		let Some(frag_shader) = &self.frag_shader else { return None;};
		let entry_point = b"main\0"; //b".." is static memory. No heap like CString::new("main")
		
		let shader_stages: Vec::<ash::vk::PipelineShaderStageCreateInfo> = vec![
			ash::vk::PipelineShaderStageCreateInfo{
				stage:	ash::vk::ShaderStageFlags::VERTEX,
				module: *vert_shader,
				p_name: entry_point.as_ptr() as *const std::os::raw::c_char,
				..Default::default()
			},
			ash::vk::PipelineShaderStageCreateInfo{
				stage:	ash::vk::ShaderStageFlags::FRAGMENT,
				module: *frag_shader,
				p_name: entry_point.as_ptr() as *const std::os::raw::c_char,
				..Default::default()
			},
		];
		
		//3. vertex pulling, don't define vertex input details
		/* for Tutorial we comment the channel lines, but are necesary:
		GPU needs to know how many bytes ignore or advance to find next vertex in memory
		Channel -> we can send different data arrays from CPU. The number says which "plug"
						we are connected to. in Scop 0 is enough. Then link in Vertex Buffer to
						same channel.
		stride ->	size of vertex3
		input_rate -> freq GPU advance to next element. Scop: we are going to draw vertices
						ones by one so it should advance by each vertex VertexInputRate::VERTEX	 

		BE CAREFULL WITH LIFETIME AS binding_descriptions will last only here and*/
		let binding_descriptions = [ash::vk::VertexInputBindingDescription::default()
			.binding(0)
			.stride(std::mem::size_of::<Vect3>() as u32)
			.input_rate(ash::vk::VertexInputRate::VERTEX)];
		let attribute_descriptions = [ash::vk::VertexInputAttributeDescription::default()
			.location(0) //shader.vert line: layout(location = 0) in vec3 inPosition; 
			.binding(0) //same as binding_descritions.binding
			.format(ash::vk::Format::R32G32B32_SFLOAT)
			.offset(0)];
		let mut vert_input_info = ash::vk::PipelineVertexInputStateCreateInfo::default();
		vert_input_info.vertex_binding_description_count = 1;
		vert_input_info.p_vertex_binding_descriptions = binding_descriptions.as_ptr();
		vert_input_info.vertex_attribute_description_count = 1;
		vert_input_info.p_vertex_attribute_descriptions = attribute_descriptions.as_ptr(); 
			
		//4. input assembly, we'll be drawing triangle lists
		let input_assembly_info = ash::vk::PipelineInputAssemblyStateCreateInfo::default()
			.topology(ash::vk::PrimitiveTopology::TRIANGLE_LIST);
		
		//5. depth/stencil configuration
		let depth_stencil_info = ash::vk::PipelineDepthStencilStateCreateInfo::default()
			.depth_test_enable(true)
			.depth_write_enable(true)
			.depth_compare_op(ash::vk::CompareOp::LESS)
			.stencil_test_enable(false);
		
		//6. dynamic rendering allows to set this up...dynamically
		let viewport_info = ash::vk::PipelineViewportStateCreateInfo::default()
		.viewport_count(1)
		.scissor_count(1);
	
	// 6b. enable dynamic state
		//let dynamic_state = Vec::<ash::vk::DynamicState>::new();
		let dynamic_state = vec![ash::vk::DynamicState::VIEWPORT, ash::vk::DynamicState::SCISSOR];
		let dynamic_state_info = ash::vk::PipelineDynamicStateCreateInfo{
			dynamic_state_count: dynamic_state.len() as u32,
			p_dynamic_states: dynamic_state.as_ptr(),
			..Default::default()
		};

		//7. rasterizer settings
		let raster_info = ash::vk::PipelineRasterizationStateCreateInfo::default()
			.polygon_mode(ash::vk::PolygonMode::FILL) //fill triangle
			//.polygon_mode(ash::vk::PolygonMode::LINE) //wire mesh
			.cull_mode(ash::vk::CullModeFlags::BACK) //no draw backface
			.front_face(ash::vk::FrontFace::COUNTER_CLOCKWISE)
			.line_width(1.0);
		// No multisampling
		let multisample_info = ash::vk::PipelineMultisampleStateCreateInfo::default()
			.rasterization_samples(ash::vk::SampleCountFlags::TYPE_1);

		// 8.Alpha-blending (disabled for now), still need attachment info and write mask
		let attach_state = ash::vk::PipelineColorBlendAttachmentState::default()
			.blend_enable(false)
			.color_write_mask(ash::vk::ColorComponentFlags::RGBA);
		let blend_info = ash::vk::PipelineColorBlendStateCreateInfo{
			attachment_count: 1,
			p_attachments: &attach_state,
			..Default::default()
		};

		//9. structure required for dynamic rendering
		let mut render_info = ash::vk::PipelineRenderingCreateInfo{
			color_attachment_count: 1,
			p_color_attachment_formats: &SWAP_CHAIN_IN_FORMAT,
			depth_attachment_format: DEPTH_FORMAT,
			..Default::default()	
		};

		//10. Create the graphics pipeline
		/*Here we can see several & pointers. It is NOT a problem about removing the LOCAL
			vectors and structs to build this info, BECAUSE vulkan function device.create_graphics_pipelines
			will make a full NEW object inside the GPU with VRam so later all can be destroyed in
			CPU (this local funcion) */
		let mut pipeline_info = ash::vk::GraphicsPipelineCreateInfo{
			stage_count: shader_stages.len() as u32, 
			p_stages: shader_stages.as_ptr(),
			p_vertex_input_state: &vert_input_info,
			p_input_assembly_state: &input_assembly_info,
			p_viewport_state: &viewport_info,
			p_rasterization_state: &raster_info,
			p_multisample_state: &multisample_info,
			p_depth_stencil_state: &depth_stencil_info,
			p_color_blend_state: &blend_info,
			p_dynamic_state: &dynamic_state_info,
			layout: pipeline_layout,
			render_pass: ash::vk::RenderPass::null(),
			
			..Default::default()	
		};

		/* ash's push_next(mut self, next) -> Self takes self BY VALUE and returns a new
			owned struct with p_next chained. Because ash Vulkan structs are Copy, calling
			it as a bare statement (`pipeline_info.push_next(...);`) chains p_next into a
			COPY that is then thrown away, leaving the original p_next = null. The result
			MUST be reassigned or the pipeline is created without PipelineRenderingCreateInfo
			(color/depth formats = VK_FORMAT_UNDEFINED) -> black screen on strict drivers. */
		pipeline_info = pipeline_info.push_next(&mut render_info);

		let Ok(pipes) = (unsafe {device.create_graphics_pipelines(ash::vk::PipelineCache::null(), &[pipeline_info], None)}) else {
			self.show_error("Error creating the pipeline");
			return None;
		};

		/*garantee vectors not destroyed until here to be assigned propertly.
			When we make internally the .as_ptr() in any vector, Rust compiler looks for 
			more use of those vectors lines below. If not find it it can trash the vectors
			so we would have bad pointer data even compiler let you compile. That way, putting
			drop, they are preserved until the end.. even they were going to be destroyed.*/
		drop(shader_stages);
		drop(dynamic_state);

		let Some(pipe) = pipes.into_iter().next() else { return None;};
		Some(pipe)
	}

	fn create_sync_resources(&mut self) -> bool {
		let Some(device) = &self.device else { return false;};
		
		let mut semaphore_type_info = ash::vk::SemaphoreTypeCreateInfo::default()
			.semaphore_type(ash::vk::SemaphoreType::TIMELINE)
			.initial_value(0);
		
		/* SAME push_next footgun as the pipeline above: the result must be reassigned.
			If discarded, semaphore_type_info is never chained, so this "timeline" semaphore
			is actually created as a BINARY one. Then wait_semaphores(value) on it is invalid
			usage -> broken frame pacing / black screen on strict drivers (RADV). */
		let semaphore_info = ash::vk::SemaphoreCreateInfo::default()
			.push_next(&mut semaphore_type_info);

		let Ok(semaphore) = (unsafe {device.create_semaphore(&semaphore_info, None)}) else {
			self.show_error("Unable to create the timeline semaphore");
			return false;
		};
		self.timeline_semaphore = Some(semaphore);

		for frame in &mut self.frame_resources {
			let semaphore_info2 = ash::vk::SemaphoreCreateInfo::default();
			let Ok(semaphore2) = (unsafe {device.create_semaphore(&semaphore_info2, None)}) else {
				self.show_error("Error creating the per-frame image-acquire semaphore");
				return false;
			};
			frame.image_adquired_semaphore = Some(semaphore2);
		}
		true
	}

	fn create_command_buffers(&mut self) -> bool {
		let Some(device) = &self.device else { return false;};
				
		for frame in &mut self.frame_resources {
			let pool_info = ash::vk::CommandPoolCreateInfo::default()
				.queue_family_index(self.gfx_queue_fam_idx);
			
			let Ok(command_pool) = (unsafe{device.create_command_pool(&pool_info, None)}) else {
				self.show_error("Unable to create command buffer pool");
				return false;
			};
			frame.command_pool = Some(command_pool);

			let cmd_alloc_info = ash::vk::CommandBufferAllocateInfo{

				command_pool: command_pool,
				level: ash::vk::CommandBufferLevel::PRIMARY,
				command_buffer_count: 1,
				..Default::default()
			};
			let Ok(command_buffer) = (unsafe{device.allocate_command_buffers(&cmd_alloc_info)}) else {
				self.show_error("Unable to allocate command buffer");
				return false;
			};
			let Some(command_buffer_first) = command_buffer.first().copied() else { return false;};
			frame.command_buffer = Some(command_buffer_first);
		}
		true
	}

	
}



/*	######################################################### 
 	####################### RUNNING #########################
	#########################################################	
*/


/*	When we save event_pump in structure, that gives us right to ask about
	events changes. .poll_iter() search in operating system, change in the 
	hardware (move mouse, change window size...), so that changes state of 
	connection with system. That is the reason it needs to be &mut.
	doc about resized event: 
	https://docs.rs/sdl2/latest/sdl2/event/enum.WindowEvent.html
	*/
impl VulkanApi {
	pub fn run(&mut self, scop_state: &mut ScopState) {
		self.running = true;
		
		while self.running {
			let Some(event_pump) = &mut self.event_pump else { return; };
			for event in event_pump.poll_iter(){
				match event {
					sdl2::event::Event::Quit { .. } => { //{..} = ignore internal values
						self.running = false;
					}
					
					sdl2::event::Event::Window { win_event: sdl2::event::WindowEvent::Resized(w, h), .. } => { 
						self.width = w as u32;
						self.height = h as u32;
						// the surface changed: rebuild the swapchain on the next frame
						self.require_swapchain_recreate = true;
						break;	
					}

					_ => {}
				}
			}
			self.render(scop_state);
		}
	}

	fn render(&mut self, scop_state: &mut ScopState) {
		// first check if our swapchain is still valid
		let Some(device) = self.device.clone() else { return; };
		
		if self.require_swapchain_recreate {
			// minimized window: extent 0 is not a valid swapchain size, wait until restored
			if self.width == 0 || self.height == 0 {
				return;
			}
			let Ok(()) = (unsafe{device.device_wait_idle()}) else { return; };
			self.destroy_swapchain();
			if !self.create_swapchain(self.width, self.height) {
				// keep the flag set so we retry next frame instead of leaving a broken state
				return;
			}
			self.require_swapchain_recreate = false;
		}
		
		//create 2 'drawers' to do the job
		let frame_res_index: u32 = self.frame_index % MAX_FRAMES_IN_FLIGHT as u32;
		self.frame_index += 1;
		/* Do NOT consume next_signal_value here. It is only incremented after a
		successful queue_submit2 (see below). If this frame returns early (resize,
		out-of-date swapchain, error...) nothing is signaled, so consuming it would
		make wait_semaphores() wait forever for a value the GPU will never reach. */
		let signal_value: u64 = self.next_signal_value as u64;
		let wait_value: u64 = Self::compute_wait_value(signal_value);
		
		let Some(timeline_semaphore) = &self.timeline_semaphore else { return; };
		let wait_info = ash::vk::SemaphoreWaitInfo {
			semaphore_count: 1,
			p_semaphores: timeline_semaphore,
			p_values: &wait_value,
			..Default::default()	
		};
        //fix bug no render triangulo pantalla en negro.
        //antes estaba sin esta condicion. Siempre ejecutaba la espera.
		if wait_value > 0 {
			let Ok(()) = (unsafe {device.wait_semaphores(&wait_info, u64::MAX)}) else { return; };
		}
		
		// now its safe to start recording commands
		let res = &mut self.frame_resources[frame_res_index as usize];
		let Some(cpool) = &res.command_pool else { return; };
		let Ok(()) = (unsafe {device.reset_command_pool(*cpool, ash::vk::CommandPoolResetFlags::empty())}) else { return; };
		
		// get the resources for this frame
		let Some(ias) = &res.image_adquired_semaphore else { return; };
		let Some(swapchain_loader) = &self.swapchain_loader else { return; };
		let Some(swapchain) = &self.swapchain else { return; };
		
		// handle resize and out-of-date images, may need swapchain recreate
		let result = unsafe {swapchain_loader.acquire_next_image(*swapchain, u64::MAX, *ias, ash::vk::Fence::null())};
		
		let idx = match result{
			Ok((image_index, is_suboptimal)) => {
				if is_suboptimal { // returned an ash::vk::Result::VK_SUBOPTIMAL_KHR
					self.require_swapchain_recreate = true;
				}
				image_index //need to return to preserve out of scope
			},
			
			Err(ash::vk::Result::ERROR_OUT_OF_DATE_KHR) => {
				self.require_swapchain_recreate = true;
				return ;
			}
			
			Err(_e) => { return; }
		};

		// begin recording commands
		let cmd_begin_info = ash::vk::CommandBufferBeginInfo::default()
			.flags(ash::vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
		let Some(command_buffer) = &res.command_buffer else {return;};
		let Ok(()) = (unsafe {device.begin_command_buffer(*command_buffer, &cmd_begin_info)}) else { return; };
	
		// transition the color and depth images
		let Some(depth_image) = &self.depth_image else { return; };
		let layout_barriers = vec![
			/* OLD_LAYOUT: on the FIRST frame each swapchain image is in UNDEFINED layout,
				not PRESENT_SRC_KHR. Since we CLEAR the color attachment every frame,
				discarding old contents is always legal, so UNDEFINED is correct for
				both the first and every subsequent frame (no contents are reused). */
			ash::vk::ImageMemoryBarrier2{
				src_stage_mask: ash::vk::PipelineStageFlags2::NONE,
				src_access_mask: ash::vk::AccessFlags2::empty(),
				dst_stage_mask: ash::vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
				dst_access_mask: ash::vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
				old_layout: ash::vk::ImageLayout::UNDEFINED,
				new_layout: ash::vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
				image: self.swapchain_images[idx as usize],
				subresource_range: ash::vk::ImageSubresourceRange{
					aspect_mask: ash::vk::ImageAspectFlags::COLOR,
					base_mip_level: 0,
					level_count: 1,
					base_array_layer: 0,
					layer_count: 1,
				},
				..Default::default()
			},
			ash::vk::ImageMemoryBarrier2{
				src_stage_mask: ash::vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS,
				src_access_mask: ash::vk::AccessFlags2::empty(),
				dst_stage_mask: ash::vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS |
					ash::vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS,
				dst_access_mask: ash::vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE,
				old_layout: ash::vk::ImageLayout::UNDEFINED,
				new_layout: ash::vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
				image: *depth_image,
				
				
				subresource_range: ash::vk::ImageSubresourceRange{
					aspect_mask: ash::vk::ImageAspectFlags::DEPTH,
					base_mip_level: 0,
					level_count: 1,
					base_array_layer: 0,
					layer_count: 1,
				},
				..Default::default()
			}
		];
		
		let dep_info = ash::vk::DependencyInfo{
			image_memory_barrier_count: layout_barriers.len() as u32,
			p_image_memory_barriers: layout_barriers.as_ptr(),
			..Default::default()
		};

		unsafe{ device.cmd_pipeline_barrier2(*command_buffer, &dep_info)};

		//setup the attachments (color and depth) and begin rendering (dynamic)
		let color_attach_info = ash::vk::RenderingAttachmentInfo::default()
			.image_view(self.swapchain_image_views[idx as usize])
			.image_layout(ash::vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
			.load_op(ash::vk::AttachmentLoadOp::CLEAR) //clear the image
			.store_op(ash::vk::AttachmentStoreOp::STORE) //keep data for presentation
			.clear_value(ash::vk::ClearValue{
				color: ash::vk::ClearColorValue{
					float32: [0.01, 0.01, 0.01, 1.0]
				}
			}
		);
		let Some(div) = &self.depth_image_view else { return ;};
		let depth_attach_info = ash::vk::RenderingAttachmentInfo::default()
			.image_view(*div)
			.image_layout(ash::vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
			.load_op(ash::vk::AttachmentLoadOp::CLEAR) //clear the depth data
			.store_op(ash::vk::AttachmentStoreOp::DONT_CARE) //don't care after rendering
			.clear_value(ash::vk::ClearValue{
				depth_stencil: ash::vk::ClearDepthStencilValue{
					depth: 1.0,
					stencil: 0
				}
			});
		let color_attachments = [color_attach_info];

		let rendering_info = ash::vk::RenderingInfo {
			render_area: ash::vk::Rect2D {
				offset: ash::vk::Offset2D {
					x: 0,
					y: 0
				},
				extent: ash::vk::Extent2D {
					width: self.swapchain_width,
					height: self.swapchain_height
				}
			},
			layer_count: 1,
			color_attachment_count: 1,
			p_color_attachments: color_attachments.as_ptr(),
			p_depth_attachment: &depth_attach_info as *const _,
			..Default::default()
		};

		// begin dynamic rendering
		unsafe { device.cmd_begin_rendering(*command_buffer, &rendering_info) };
		
		//set the viewpot and scissor state
		let viewport = ash::vk::Viewport {
			x: 0.0, y: 0.0,
			width: self.swapchain_width as f32,
			height: self.swapchain_height as f32,
			min_depth: 0.0, //min_depth & max_depth were not in C++
			max_depth: 1.0
		};
		unsafe { device.cmd_set_viewport(*command_buffer, 0, &[viewport])}

		let scissor = ash::vk::Rect2D {
			offset: ash::vk::Offset2D {
				x: 0, y: 0
			},
			extent: ash::vk::Extent2D {
				width: self.swapchain_width,
				height: self.swapchain_height
			}
		};
		unsafe { device.cmd_set_scissor(*command_buffer, 0, &[scissor])}
	
		//draw our triangle
		let Some(pipeline) = &self.pipeline else { return; };
		unsafe { device.cmd_bind_pipeline(*command_buffer, ash::vk::PipelineBindPoint::GRAPHICS, *pipeline)}
		
		if let Some(v_buffer) = &self.vertex_buffer {
    		let buffers = [*v_buffer];
    		let offsets = [0]; 
    
    		unsafe {
        		device.cmd_bind_vertex_buffers(
            		*command_buffer,
            		0,          // primer binding
            		&buffers,   // array de buffers
            		&offsets,   // array de offsets
        		);
   			 }
		}

		//Calculate transformation matrix and pass to Vulkan as vertical ruled one
		/*the ash cmd_push_constants is different as in C++ because it joins 2 parameters into 1.
		So you have to pass a &[u8], that is an slice of bytes, that has the mem address plus
		the number of data.
		std::slice::from_raw_parts(pointer, length) */
		let aux: Matrix<4, 4> = calculate_mvp(scop_state);
		let mvp_data = aux.get_vertical_matrix();
		if let Some(pipeline_layout) = self.pipeline_layout {
			unsafe { 
				let bytes = std::slice::from_raw_parts(
					mvp_data.as_ptr() as *const u8,
					std::mem::size_of_val(&mvp_data), //4(rows) * 4(cols) * 4(float bytes)
				);
				
				device.cmd_push_constants(
					*command_buffer,
					pipeline_layout,
					ash::vk::ShaderStageFlags::VERTEX,
					0,
					bytes,
				);
			}
		};
		
		unsafe { device.cmd_draw(*command_buffer, self.vertex_count, 1, 0, 0) };
				
		//end dynamic rendering
		unsafe { device.cmd_end_rendering(*command_buffer) };

		//transition the image from color attachment to presentation so we can show it
		let present_layout_barrier = ash::vk::ImageMemoryBarrier2 {
			src_stage_mask: ash::vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
			src_access_mask: ash::vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
			dst_stage_mask: ash::vk::PipelineStageFlags2::NONE,
			dst_access_mask: ash::vk::AccessFlags2::empty(),
			old_layout: ash::vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
			new_layout: ash::vk::ImageLayout::PRESENT_SRC_KHR,
			image: self.swapchain_images[idx as usize],
			subresource_range: ash::vk::ImageSubresourceRange {
				aspect_mask: ash::vk::ImageAspectFlags::COLOR,
				base_mip_level: 0,
				level_count: 1,
				base_array_layer: 0,
				layer_count: 1
			},
			..Default::default()
		};

		let present_dep_info = ash::vk::DependencyInfo {
			image_memory_barrier_count: 1,
			p_image_memory_barriers: &present_layout_barrier,
			..Default::default()
		};
		unsafe { device.cmd_pipeline_barrier2(*command_buffer, &present_dep_info)};
		let Ok(()) = (unsafe {device.end_command_buffer(*command_buffer)}) else { return; };
		
		//ensure swapchain image is actually vailable to start color output
		let image_acquire_wait_info = ash::vk::SemaphoreSubmitInfo {
			semaphore: *ias,
			stage_mask: ash::vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT, //wait before drawing to image
			..Default::default()
		};
		//signal that the image can be presented
		let Some(tls) = &self.timeline_semaphore else { return; };
		let semaphore_signals = vec![
			ash::vk::SemaphoreSubmitInfo { //render work completion signal
				semaphore: self.render_complete_semaphores[idx as usize],
				stage_mask: ash::vk::PipelineStageFlags2::ALL_GRAPHICS,
				..Default::default()	
			},
			ash::vk::SemaphoreSubmitInfo { //entire frame is completed (timeline)
				semaphore: *tls,
				value: signal_value,
				stage_mask: ash::vk::PipelineStageFlags2::ALL_COMMANDS,
				..Default::default()
			}
		]; 
		let cmd_submit_info = ash::vk::CommandBufferSubmitInfo {
			command_buffer: *command_buffer,
			..Default::default()
		};
		let submit_info = ash::vk::SubmitInfo2 {
			wait_semaphore_info_count: 1,
			p_wait_semaphore_infos: &image_acquire_wait_info, //ensure the image is ready
			command_buffer_info_count: 1,
			p_command_buffer_infos: &cmd_submit_info,
			signal_semaphore_info_count: semaphore_signals.len() as u32,
			p_signal_semaphore_infos: semaphore_signals.as_ptr(),
			..Default::default()
		};
		let Some(gfx_queue) = &self.gfx_queue else { return; };
		let Ok(()) = (unsafe{device.queue_submit2(*gfx_queue, &[submit_info], ash::vk::Fence::null())}) else { return; };
		// the timeline value is really going to be signaled: now it is safe to consume it
		self.next_signal_value += 1;
	
		//present the image
		let present_info = ash::vk::PresentInfoKHR {
			wait_semaphore_count: 1,
			p_wait_semaphores: &self.render_complete_semaphores[idx as usize] as *const _,
			swapchain_count: 1,
			p_swapchains: &*swapchain as *const _, //because swapchain is reference, so first * and then obtain &
			p_image_indices: &idx as *const _,
			p_results: std::ptr::null_mut(),
			..Default::default()
		};
		//let Some(surface_loader) = &self.surface_loader else { return; };
		let Ok(_) = (unsafe{ swapchain_loader.queue_present(*gfx_queue, &present_info) }) else { return; };
	}

	fn destroy_swapchain(&mut self) {
		let Some(device) = &self.device else { return; };
		
		//destroy all imageviews
		for siv in &self.swapchain_image_views {
			unsafe {device.destroy_image_view(*siv, None);};
		}
		self.swapchain_image_views.clear();
		
		//destroy all render semaphores
		for rcs in &self.render_complete_semaphores {
			unsafe { device.destroy_semaphore(*rcs, None);};
		}
		self.render_complete_semaphores.clear();

		if let (Some(swapchain), Some(sloader)) = (&self.swapchain, &self.swapchain_loader) {
			unsafe { sloader.destroy_swapchain(*swapchain, None); };
			self.swapchain = None;
		}

		// destroy the depth buffer along with the swapchain
		if let (Some(div), Some(vmaa), Some(dia), Some(di)) = (
			&self.depth_image_view,
			&self.vma_allocator,
			&mut self.depth_image_allocation,
			&self.depth_image,)
		{		
			unsafe { device.destroy_image_view(*div, None);};
			unsafe { vmaa.destroy_image(*di, dia)};
			self.depth_image_view = None;
			self.depth_image = None;
		}
	}
}

impl VulkanApi {
	pub fn shutdown(&mut self) {
		if let Some(device) = &self.device {
			// wait in case resources are in use
			if let Err(e) = unsafe { device.device_wait_idle() } {
				eprintln!("Error waiting device in shutdown: {:?}", e);
			}

			// frame / sync object cleanup
			if let Some(timeline_semaphore) = self.timeline_semaphore {
				unsafe { device.destroy_semaphore(timeline_semaphore, None)};	
			}
			for res in &self.frame_resources {
				if let Some(image_adquired_semaphore) = res.image_adquired_semaphore {
					unsafe { device.destroy_semaphore(image_adquired_semaphore, None) };
				}
				if let Some(command_pool) = res.command_pool {
					unsafe { device.destroy_command_pool(command_pool, None) };
				}
			}

			// pipeline cleanup
			if let Some(pipeline_layout) = self.pipeline_layout {
				unsafe { device.destroy_pipeline_layout(pipeline_layout, None)};
			}
			if let Some(pipeline) = self.pipeline {
				unsafe { device.destroy_pipeline(pipeline, None)};
			}

			// cleanup shaders
			if let Some(vert_shader) = self.vert_shader {
				unsafe { device.destroy_shader_module(vert_shader, None)};
			}
			if let Some(frag_shader) = self.frag_shader {
				unsafe { device.destroy_shader_module(frag_shader, None)};
			}
		}
			
		// cleanup swapchain
		self.destroy_swapchain();

		//VMA
		if let (Some(allocator), Some(v_buffer), Some(mut v_allocation)) = (
				&self.vma_allocator,
				self.vertex_buffer.take(),
				self.vertex_allocation.take()) {
			unsafe { allocator.destroy_buffer(v_buffer, &mut v_allocation) };
		}
		
		/*using take it drops vma_allocator Option out of this scope
		it doesn't exist vmaDestroyAllocator(vmaAllocator); */
		if let Some(_allocator) = self.vma_allocator.take() {}

		// cleanup Vulkan
		if let Some(device) = &self.device {
			unsafe { device.destroy_device(None) };
		}
		if let (Some(loader), Some(surface)) = (&self.surface_loader, self.surface) {
			unsafe { loader.destroy_surface(surface, None) };
		}
		
		//vulkan_instance:			Option<ash::Instance>,
		if let Some(vulkan_instance) = &self.vulkan_instance {
			unsafe {vulkan_instance.destroy_instance(None)};
		}

		// cleanup SDL
		/*Antes no guardaba la variable sdl_context que moria en el initialize
		al terminar. Eso hace que se active el limpiador de sdl, por que no existe
		el quit_sdl en rust, asi que al no encontrar todo construido, pararia de 
		liberar y quedaria cojo. De esta manera sobrevive el context y al
		final es lo ultimo por liberar. Las fugas se deben al propio SDL2 */
		if let Some(_window) = self.window.take() {}
		if let Some(_event_pump) = self.event_pump.take() {}
		if let Some(_sdl_context) = self.sdl_context.take() {}
	}
}
