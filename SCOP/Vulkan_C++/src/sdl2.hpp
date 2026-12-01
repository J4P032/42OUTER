/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl2.hpp                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 13:36:19 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/01 13:37:01 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#ifndef SDL2_HPP
# define SDL2_HPP

# include "ScopState.hpp"
# include "vulkan_init.hpp"
#ifdef USING_SDL2
# include <SDL2/SDL.h>
#else
# include <SDL3/SDL.h>
#endif


bool	sdl2(VulkanInit& ,SDL_Event&, ScopState&);


#endif
