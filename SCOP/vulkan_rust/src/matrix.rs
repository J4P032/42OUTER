/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   matrix.rs                                          :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/11/16 10:48:09 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/16 13:18:47 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#[derive(Copy, Clone)]
pub struct Matrix<const ROWS: usize, const COLS: usize>{
	matrix: [[f32; COLS]; ROWS],
}

//-------------------------------------------------------------
//-------------------------------------------------------------


use std::ops::{AddAssign, Mul, MulAssign};

//CONSTRUCTOR
impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS>{
	pub const fn new() -> Self{
		Self { matrix: [[0.0; COLS]; ROWS]}
	}

	pub const fn new_from_matrix(m: &Matrix<ROWS, COLS>) -> Self{
		Self {matrix: m.matrix}
	}
}

//better performance for Scop as all are 4x4 matrix
impl Matrix<4,4>{
    pub const fn new_4x4() -> Self{
        const identity : [[f32; 4]; 4] = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ];
       Self { matrix : identity}
    }
}


//GETTER
impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS>{
	pub fn get_matrix(&self) -> [[f32; COLS]; ROWS]{
		self.matrix
	}

	pub fn get_vertical_matrix(&self) -> [[f32; ROWS]; COLS] {
		let mut arr = [[0.0; ROWS]; COLS];
		for col in 0..COLS{
			for row in 0..ROWS{
				arr[col][row] = self.matrix[row][col];
			}
		}
		arr
	}
}

//SETTER
impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS>{
	pub fn set_matrix(&mut self, row: usize, col: usize, num: f32){
		self.matrix[row][col] = num;	
	}

	pub fn set_identity(&mut self){
  		for row in 0..ROWS{
			for col in 0..COLS{
				if row == col{
					self.matrix[row][col] = 1.0;
				}
				else {
					self.matrix[row][col] = 0.0;
				}
			}
		}
	}
}

//OPERATOR*
impl<const ROWS: usize, const COLS: usize, const OTHER_COLS: usize> Mul<&Matrix<COLS, OTHER_COLS>> for &Matrix<ROWS, COLS>{
	type Output = Matrix<ROWS, OTHER_COLS>;
	fn mul(self, m: &Matrix<COLS, OTHER_COLS>) -> Matrix<ROWS, OTHER_COLS>{
		let mut aux = Matrix { matrix: [[0.0; OTHER_COLS]; ROWS]};
		
		for row in 0..ROWS{
			for ocol in 0..OTHER_COLS{
				let mut solution = 0.0;
				for col in 0..COLS{
					solution += self.matrix[row][col] * m.matrix[col][ocol];
				}
				aux.matrix[row][ocol] = solution;
			} 
		}
		aux
	}
}

//PRINT
impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS>{
	pub fn print(&self){
		for row in 0..ROWS{
			for col in 0..COLS{
				print!("{} ", self.matrix[row][col]);
			}
			println!();
		}
	}
}
