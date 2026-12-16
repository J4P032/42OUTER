/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl2.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/16 15:17:15 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 16:18:51 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

use crate::vulkan_api::VulkanApi;
use crate::scopstate::ScopState;

pub fn events_sdl2(vulkan : &mut VulkanApi, scop_state: &mut ScopState) -> bool{
	let Some(events) = &mut vulkan.event_pump else { return false; };
    for event in events.poll_iter(){
				match event {
                   	
                    //WINDOW QUIT
                    sdl2::event::Event::Quit { .. } => { //{..} = ignore internal values
						return false;
					}
                    
                    //WINDOW RESIZE
                    sdl2::event::Event::Window { win_event: sdl2::event::WindowEvent::Resized(w, h), .. } => { 
						vulkan.width = w as u32;
						vulkan.height = h as u32;
						vulkan.require_swapchain_recreate = true;
						break;	
					}
                    
                    //CAM FORWARD W
                    sdl2::event::Event::KeyDown { keycode: Some(sdl2::keyboard::Keycode::W), .. } => {
                        scop_state.cam_z -= 0.01;
                    }

                    //CAM BACKWARDS S
                    sdl2::event::Event::KeyDown { keycode: Some(sdl2::keyboard::Keycode::S), .. } => {
                        scop_state.cam_z += 0.01;
                    }
                        
                    //CAM FOCUS F
                    sdl2::event::Event::KeyDown { keycode: Some(sdl2::keyboard::Keycode::F), .. } => {
                        scop_state.cam_z = 2.0;
                    }
					
					_ => {}
				}
	}
    true
}