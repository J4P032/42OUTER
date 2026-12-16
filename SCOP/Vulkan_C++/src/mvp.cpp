/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mvp.cpp                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/18 15:26:39 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 14:09:22 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*Punto_pantalla = Proyección × Vista × Modelo × Punto_3D
la rotacion y escala estan en al matriz a la izda de 3 x 3. La translacion en
la columna ultima */
#include "mvp.hpp"

using	std::cos;
using	std::sin;

Matrix<4, 4> translation_matrix(float t){
	(void)t;
	Matrix<4, 4> translation;
	translation.set_identity();
	translation.set_matrix(2, 3, 0.5f);
	return translation;
}

/*Rotando en Y (vertical) se debe quedar igual la Y. que es la segunda fila y 
columna */
Matrix<4, 4> rotation_matrix(float angle){
	Matrix<4, 4> rotation;
	float c = cos(angle);
	float s = sin(angle);
	rotation.set_identity();
	rotation.set_matrix(0, 0, c);
	rotation.set_matrix(0, 2, s);
	rotation.set_matrix(2, 0, -s);
	rotation.set_matrix(2, 2, c);
	return rotation;
}

Matrix<4, 4> scale_matrix(float s){
	Matrix<4, 4> scale;
	scale.set_identity();
	scale.set_matrix(0, 0, s);
	scale.set_matrix(1, 1, s); //-y in vulkan it was put for not proyection
	scale.set_matrix(2, 2, s);
	return scale;
}

Matrix<4, 4> translation_view(ScopState& scopState){
	Matrix<4, 4> tv;
	tv.set_identity();
	tv.set_matrix(2, 3, scopState.cam_z);
	return tv;
}

Matrix<4, 4> persp(VulkanInit& vulkanInit, ScopState& scopState){
	(void)scopState;
    Matrix<4, 4> proj;
    proj.set_identity();
    proj.set_matrix(3, 3, 0.0f);

	float fov = 45.0f * (PI / 180.0f);
    float aspect;
    if (vulkanInit.get_height() > 0) {
	    aspect = static_cast<float>(vulkanInit.get_width()) / static_cast<float>(vulkanInit.get_height());
    } else {
        aspect = 1.0;
    }
    float near = 0.1f;
	float far = 100.0f;
	float f = 1.0f / std::tan(fov / 2.0f);

    if (aspect != 0.0f)
	    proj.set_matrix(0, 0, f / aspect);
	proj.set_matrix(1, 1, -f); //-f because vulkan
	proj.set_matrix(2, 2, far / (far - near));
	proj.set_matrix(2, 3, -(far * near) / (far - near));
	proj.set_matrix(3, 2, 1.0f);

	return proj;
}

Matrix<4, 4> calculate_mvp(VulkanInit& vulkanInit, ScopState& scopState){
	const auto seconds = time_passed(scopState.start_time);
	scopState.start_time = grab_time();
	scopState.y_angle += seconds.count() * PI;
	scopState.y_angle = std::fmod(scopState.y_angle, 2.0f * PI); //Start from 0.0f again when 2PI

	auto Tmodel = translation_matrix(1.0);
	auto Rmodel = rotation_matrix(scopState.y_angle);
	auto Smodel = scale_matrix(0.34f);
	auto Model = Tmodel * Rmodel * Smodel;

	auto Tview = translation_view(scopState);
	auto perspective = persp(vulkanInit, scopState);
	auto mvp = perspective * Tview * Model;	
	
	return mvp;
}
