/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mvp.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/23 14:21:03 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 14:19:32 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

pub use crate::matrix::Matrix;
use crate::scopstate::ScopState;
use std::f32::consts::PI;

pub fn translation_matrix(_t: f32) -> Matrix<4,4>{
	let mut translation: Matrix<4,4> = Matrix::new_4x4();
	translation.set_matrix(2, 3, 0.5);
	translation
}

pub fn rotation_matrix(angle: f32) -> Matrix<4,4>{
	let mut rotation = Matrix::new_4x4();
	let c = angle.cos();
	let s = angle.sin();
	rotation.set_matrix(0, 0, c);
	rotation.set_matrix(0, 2, s);
	rotation.set_matrix(2, 0, -s);
	rotation.set_matrix(2, 2, c);
	rotation
}

pub fn scale_matrix(s: f32) -> Matrix<4,4>{
	let mut scale = Matrix::new_4x4();
	scale.set_matrix(0, 0, s);
	scale.set_matrix(1, 1, s); //if not viewMatrix put -s
	scale.set_matrix(2, 2, s);
	scale
}

pub fn translation_view(scop_state: &mut ScopState) -> Matrix<4, 4>{
    let mut tv = Matrix::new_4x4();
    tv.set_matrix(2, 3, scop_state.get_camz());
    tv
}

pub fn persp(size: (u32, u32), _scop_state: &mut ScopState) -> Matrix<4,4>{
    let mut proj = Matrix::new_4x4();
    proj.set_matrix(3, 3, 0.0);
    let fov = 45.0 * (PI / 180.0);
    let aspect = if size.1 > 0 {
        (size.0 as f32) / (size.1 as f32)
    } else { 1.0 };
    let near = 0.1;
    let far = 100.0;
    let f = 1.0 / (fov / 2.0).tan();
    
    if aspect != 0.0{
        proj.set_matrix(0, 0, f / aspect);
    }
    proj.set_matrix(1, 1, -f); //-f because vulkan
	proj.set_matrix(2, 2, far / (far - near));
	proj.set_matrix(2, 3, -(far * near) / (far - near));
	proj.set_matrix(3, 2, 1.0);
    proj
}


pub fn calculate_mvp(size: (u32, u32), scop_state: &mut ScopState) -> Matrix<4, 4>{
	let mut unit: Matrix<4,4> = Matrix::new();
	let seconds = std::time::Instant::now() - scop_state.get_start_time();
	scop_state.set_y_angle(seconds);
	scop_state.grab_time();
	
	let tr = translation_matrix(1.0);
	let ro = rotation_matrix(scop_state.get_y_angle());
	let sc = scale_matrix(0.34);
    let ortho = &(&tr * &ro) * &sc;

    let translation_view = translation_view(scop_state);
    let perspective = persp(size, scop_state);
    let mvp = &(&perspective * &translation_view) * &ortho; 
    mvp
}
