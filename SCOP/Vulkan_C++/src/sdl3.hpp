/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   sdl3.hpp                                           :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 12:20:49 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/01 13:54:14 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#ifndef SDL3_HPP
# define SDL3_HPP

# include "ScopState.hpp"
# include "vulkan_init.hpp"
# include <SDL3/SDL.h>

bool	sdl3(VulkanInit& ,SDL_Event&, ScopState&);

#endif
