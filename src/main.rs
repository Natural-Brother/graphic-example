#![allow(warnings)] 
use glium::Surface;
use std::env;
use std::fs;
mod Loadshader;
use Loadshader::drawen;

#[macro_use]
extern crate glium;

fn main() {

    let event_loop = glium::winit::event_loop::EventLoopBuilder::new().build().expect("event loop building");
    let (window,mut  display) = glium::backend::glutin::SimpleWindowBuilder::new().build(&event_loop);

    let vertex_shader_src = "vert_shader.glsl";

    let fragment_shader_src = "tex_shader.glsl";
    println!("{}",fs::read_to_string(vertex_shader_src).unwrap());
    //let mut program = glium::Program::from_source(&display, vertex_shader_src, fragment_shader_src, None).unwrap();

    let mut tile_buff = Loadshader::render_tile{
        floor_buffer : vec![],
    };
    let acacia_tile = Loadshader::tile{
        pos : (0,0),
        texture : String::from("statue.png"),
        vert_shader : String::from(vertex_shader_src).clone(),
        frag_shader : String::from(fragment_shader_src).clone(),};

    let mut acacia_chunk = Loadshader::Chunk::new((0,0),&acacia_tile);


    tile_buff.addChunk(&mut acacia_chunk);


    let mut maxswell: f32 = 0.0;

    let _ = event_loop.run(move |event, window_target| {
        match event {
            glium::winit::event::Event::WindowEvent { event, .. } => match event {
            glium::winit::event::WindowEvent::CloseRequested => window_target.exit(),
            glium::winit::event::WindowEvent::RedrawRequested => {
                maxswell += 0.02;
                let x_off = maxswell.sin() * 0.5;
            /*let uniforms = uniform! {
                    matrix: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [ x_off , 0.0, 0.0, 1.0f32],],
                    tex: &texture,};*/

                let mut framinou = display.draw();

                framinou.clear_color(0.0,0.0,1.0,1.0);
                framinou.render_chunk(&tile_buff,&mut display);
                //framinou.draw(&vertex_buffer, &indices, &program, &uniforms, &Default::default()).unwrap();

                framinou.finish().unwrap();
            },
        _ => (),
        },
        glium::winit::event::Event::AboutToWait => {
            window. request_redraw();
        },
        _ => (),
    };
});
}
