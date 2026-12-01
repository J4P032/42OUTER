/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl2.hpp                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 13:36:19 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/01 13:53:19 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#ifndef SDL2_HPP
# define SDL2_HPP

# include "ScopState.hpp"
# include "vulkan_init.hpp"
# include <SDL2/SDL.h>

bool	sdl2(VulkanInit& ,SDL_Event&, ScopState&);

#endif
