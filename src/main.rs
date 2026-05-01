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
    let (window,mut display) = glium::backend::glutin::SimpleWindowBuilder::new().build(&event_loop);

    let vertex_shader_src = "shaders/vert_shader.glsl";

    let fragment_shader_src = "shaders/tex_shader.glsl";

    let mut a_scene = Loadshader::scene{
        world : vec![],
        floor_buffer : vec![],
        light : ([-1.0,0.0f32],[1.0,0.5,0.0f32]),
        camera : ([0.0,0.0],5.0),
        texture_index : vec![],
        shader_index : vec![],
    };
    let acacia_tile = Loadshader::tile{
        pos : (0,0),
        texture_index : a_scene.addTexture(String::from("assets/acacia_log.png"),&mut display),
        ntexture_index : a_scene.addTexture(String::from("assets/acacia_log_n.png"),&mut display),
        vert_shader_index : a_scene.addshader(String::from(vertex_shader_src)),
        frag_shader_index : a_scene.addshader(String::from(fragment_shader_src)),
        };

    let mut acacia_chunk : Loadshader::chunk = Loadshader::Chunk::new((1,0),&acacia_tile);
    a_scene.world.push(Loadshader::Chunk::new((0,0),&acacia_tile));
    a_scene.world.push(Loadshader::Chunk::new((-1,0),&acacia_tile));
    a_scene.world.push(Loadshader::Chunk::new((-1,-1),&acacia_tile));
    a_scene.world.push(Loadshader::Chunk::new((0,-1),&acacia_tile));


    let mut maxswell: f32 = 0.0;

    let _ = event_loop.run(move |event, window_target| {
        match event {
            glium::winit::event::Event::WindowEvent { event, .. } => match event {
            glium::winit::event::WindowEvent::CloseRequested => window_target.exit(),
            glium::winit::event::WindowEvent::RedrawRequested => {
                maxswell += 0.1;
                let x_off = maxswell.sin() * 0.5;
            /*let uniforms = uniform! {
                    matrix: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [ x_off , 0.0, 0.0, 1.0f32],],
                    tex: &texture,};*/

                let mut framinou = display.draw();
                a_scene.light.0 = [maxswell.sin(),maxswell.cos()];
                framinou.clear_color(0.0,0.0,1.0,1.0);
                framinou.render_scene(&a_scene,&mut display);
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
