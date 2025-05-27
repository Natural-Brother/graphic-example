use glium::Surface;
#[macro_use]
extern crate glium;

fn main() {

    


    let event_loop = glium::winit::event_loop::EventLoopBuilder::new().build().expect("event loop building");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new().build(&event_loop);





   
    

    #[derive(Copy, Clone)]
    struct Vertex {
    position: [f32; 2],
    }
    implement_vertex!(Vertex, position);

 

    

    let vertex_shader_src = r#"
    #version 140
    in vec2 position;
    uniform float x;
    uniform float t;
    out float ti;
    out vec2 uv;
    void main() {
    ti = t;
      uv = vec2((vec2(1.0+1.0)+position)/2.0) + t;
        gl_Position = vec4(position*x, 0.0, 1.0);
    }
"#;

let fragment_shader_src = r#"
    #version 140
    in vec2 uv;
    in float ti;
    out vec4 color;

    void main() {   
        color = vec4(0.5 + 0.5*cos(ti+floor(uv.x*5.0 + uv.y*5.0)/3.0+vec3(0,2,4)), 1.0);
    }
"#;

let program = glium::Program::from_source(&display, vertex_shader_src, fragment_shader_src, None).unwrap();


let mut maxswell: f32 = 0.0;

let _ = event_loop.run(move |event, window_target| {
    match event {
        glium::winit::event::Event::WindowEvent { event, .. } => match event {
        glium::winit::event::WindowEvent::CloseRequested => window_target.exit(),
         glium::winit::event::WindowEvent::RedrawRequested => {
            maxswell += 0.02;
            let x_off = maxswell.sin() * 0.5;
            let vertex1 = Vertex { position: [-1.0, -1.0] };
            let vertex2 = Vertex { position: [ 1.0,  -1.0] };
            let vertex3 = Vertex { position: [ 0.0, 1.0] };
            let shape = vec![vertex1, vertex2, vertex3];   
            let vertex_buffer = glium::VertexBuffer::new(&display, &shape).unwrap();
            let indices = glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList);
            let mut framinou = display.draw();
            framinou.clear_color(0.0,0.0,1.0,1.0);
                    framinou.draw(&vertex_buffer, &indices, &program, &uniform!{x:x_off,t:maxswell}, &Default::default()).unwrap();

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
