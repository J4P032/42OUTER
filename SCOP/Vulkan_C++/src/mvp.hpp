/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mvp.hpp                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/18 15:24:30 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/01 16:24:49 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#ifndef MVP_HPP
# define MVP_HPP

# include "Matrix.hpp"
# include "ScopState.hpp"
# include "vulkan_init.hpp"

Matrix<4, 4> calculate_mvp(VulkanInit&, ScopState&);
Matrix<4, 4> translation_matrix(float);
Matrix<4, 4> rotation_matrix(float);
Matrix<4, 4> scale_matrix(float);

Matrix<4, 4> translation_view(ScopState& scopState);
Matrix<4, 4> persp(VulkanInit&, ScopState&);


#endif
