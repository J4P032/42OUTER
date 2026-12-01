/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl3.cpp                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 12:25:06 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/01 16:39:03 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*SDL_Event es una UNION de estructuras como:
	typedef union SDL_Event{
		Uint32 					type; 	//todos
		SDL_WindowEvent 		window; //ventana
		SDL_KeyboardEvent 		key; 	//tecla
		SDL_MouseButtonEvent	button; //raton
		//....
	} SDL_Event;
	 
Por lo tanto preguntamos que type es y nos metemos dentro
de cada una de las estructuras viendo su valor
Más info: https://wiki.libsdl.org/SDL3/SDL_Event*/

#include "sdl3.hpp"

bool	sdl3(VulkanInit& vulkanInit,SDL_Event& event, ScopState& scopState){
	if (event.type == SDL_EVENT_QUIT){
		vulkanInit.set_running(false);
		return false;
	}
	
	else if (event.type == SDL_EVENT_WINDOW_RESIZED){
		vulkanInit.set_width(event.window.data1);
		vulkanInit.set_height(event.window.data2);
		return false;
	}

	else if (event.type == SDL_EVENT_KEY_DOWN){
		//tranlación cámara Z
		if (event.key.key == SDLK_W){
			scopState.cam_z += 0.01f;
			/* if (scopState.cam_z > 1.0f)
				scopState.cam_z = 1.0f; */
		}

		//tranlación cámara -Z
		if (event.key.key == SDLK_S){
			scopState.cam_z -= 0.01f;
			/* if (scopState.cam_z < -1.0f)
				scopState.cam_z = -1.0f; */
		}
		
		//reset camara a centro 0,0,4.0
		if (event.key.key == SDLK_F){
			scopState.cam_z = 2.0f;
		}
	}
	return true;	
}
