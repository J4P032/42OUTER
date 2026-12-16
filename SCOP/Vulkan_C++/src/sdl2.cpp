/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl2.cpp                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 13:37:09 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 11:53:53 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#include "sdl2.hpp"

//más info: https://wiki.libsdl.org/SDL2/SDL_Event

bool	sdl2(VulkanInit& vulkanInit ,SDL_Event& event, ScopState& scopState){
	if (event.type == SDL_QUIT){
		vulkanInit.set_running(false);
		return false;
	}

	else if (event.type == SDL_WINDOWEVENT && event.window.event == SDL_WINDOWEVENT_RESIZED){
		vulkanInit.set_width(event.window.data1);
		vulkanInit.set_height(event.window.data2);
        vulkanInit.set_require_swapchain_recreate(true);
		return false;
	}

	else if (event.type == SDL_KEYDOWN){
		//tranlación cámara Z
		if (event.key.keysym.sym == SDLK_w){
			scopState.cam_z += 0.01f;
			/* if (scopState.cam_z > 1.0f)
				scopState.cam_z = 1.0f; */
		}
		
		//tranlación cámara Z
		if (event.key.keysym.sym == SDLK_s){
			scopState.cam_z -= 0.01f;
			/* if (scopState.cam_z < -1.0f)
				scopState.cam_z = -1.0f; */
		}

		//reset camara a centro 0,0,4.0
		if (event.key.keysym.sym == SDLK_f){
			scopState.cam_z = 2.0f;
		}
	}
	
	return true;
}
