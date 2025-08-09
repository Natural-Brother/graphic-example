use glium::Surface;
use std::fs;

#[derive(Default,Clone)]
pub struct tile{
    pub pos : (u32,u32),
    pub texture:  String,
    pub vert_shader : String,
    pub frag_shader :  String,
}
/*#[derive(Clone)]
pub struct graphic_buffers{
    pub vertex_buffer :  glium::VertexBuffer<Vertex>,
    pub indices :  glium::index::NoIndices,
    pub uniforms :  glium::program::Uniform,
    pub behavior : glium::uniforms::SamplerBehavior,
    pub shaders :  glium::program::Program,
}

pub trait Graphic_buffers{
        fn new(arg_vertex_buffer :  glium::VertexBuffer<Vertex>,
            arg_indices :  glium::index::NoIndices,
            arg_uniforms :  glium::program::Uniform,
            arg_behavior : glium::uniforms::SamplerBehavior,
            arg_shaders :  glium::program::Program)-> Self;
}

impl Graphic_buffers for graphic_buffers{
    fn new(arg_vertex_buffer :  glium::VertexBuffer<Vertex>,
            arg_indices :  glium::index::NoIndices,
            arg_uniforms :  glium::program::Uniform,
            arg_behavior : glium::uniforms::SamplerBehavior,
            arg_shaders :  glium::program::Program)-> Self{
                Self{vertex_buffer : arg_vertex_buffer,
                    indices : arg_indices,
                    uniforms : arg_uniforms,
                    behavior : arg_behavior,
                    shaders : arg_shaders}
    }
}*/

#[derive(Default,Clone)]
pub struct chunk{
    pub pos : (u32,u32),
    pub tiles : Vec<Vec<tile>>,
}   

pub trait Chunk{
 fn new(pos : (u32,u32),otile : &tile) -> Self;
 fn fill(&mut self,otile : &tile);
}

impl Chunk for chunk {
     fn new(pos : (u32,u32),otile : &tile) -> Self{
        let mut newTiles : Vec<Vec<tile>>=  vec![vec![otile.clone(); 4]; 4];
        for i in 0..4{
            for j in 0..4{
                let mut newTile = otile.clone();
                newTile.pos = (j,i);
                newTiles[j as usize][i as usize] = newTile;
            }
        }



        Self{pos:pos,tiles:newTiles}
    }
    fn fill(&mut self,otile : &tile){
        for i in 0..4{
            for j in 0..4{
                let mut newTile = otile.clone();
                newTile.pos = (j,i);
                self.tiles[j as usize][i as usize] = newTile;
            }
        }
    }
}

#[derive(Default)]
pub struct scene{
    pub chunks : [[chunk;4];4],
    pub camera_pos : (f32,f32),
    pub camera_size : (f32,f32),
}



#[derive(Copy, Clone)]
pub struct Vertex {
    position: [f32; 2],
    texture_coordinates: [f32; 2],
}
implement_vertex!(Vertex, position,texture_coordinates);

pub struct render_tile{
    pub floor_buffer : Vec<tile>,
}

impl render_tile{
    pub fn addChunk(&mut self, chunk :  & chunk){
        for i in 0..4{
            for j in 0..4{
                self.floor_buffer.push(chunk.tiles[j][i].clone());
            }
        }
    }
}

pub struct render_chunk{
    pub chunk_buffer : Vec<chunk>,
}

impl render_chunk{
    /*pub fn addChunk(&mut self, chunk :  &mut chunk){
        for i in 0..4{
            for j in 0..4{
                self.chunk_buffer.push(chunk.tiles[j][i].clone());
            }
        }
    }*/
}

pub trait drawen{
 //fn render_chunk_buffers(&mut self,rendering : &mut render_chunk,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>);
 fn render_chunk(&mut self,rendering : &render_tile,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>);
}

fn loadTexture(tex_name : String, display : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>) -> glium::texture::Texture2d{
    let image = image::load(std::io::Cursor::new(std::fs::read(&tex_name.as_str()).unwrap()),
                        image::ImageFormat::Png).unwrap().to_rgba8();
    let image_dimensions = image.dimensions();
    let image = glium::texture::RawImage2d::from_raw_rgba_reversed(&image.into_raw(), image_dimensions);
    let texture = glium::texture::Texture2d::new(display, image).unwrap();
    texture
}

fn loadShader(shader_name : String) -> String{
    std::fs::read_to_string(shader_name).expect("Le chargement du fichier a explosé.")
}

impl drawen for glium::Frame{

    /*fn render_chunk_buffers(&mut self,rendering : &mut render_chunk,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>){
        let rd_tl : render_tile;
        for chunk in rendering.chunk_buffer.iter(){
            rd_tl.addChunk(&chunk);
           self.render_chunk(&rd_tl,disp);
        }
    }*/

    fn render_chunk(&mut self,rendering : & render_tile,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>){
        let shapet = vec![
        Vertex { position: [-0.5, -0.5], texture_coordinates: [0.0, 0.0] },
        Vertex { position: [ 0.5, -0.5], texture_coordinates: [1.0, 0.0] },
        Vertex { position: [ 0.5,  0.5], texture_coordinates: [1.0, 1.0] },

        Vertex { position: [ 0.5,  0.5], texture_coordinates: [1.0, 1.0] },
        Vertex { position: [-0.5,  0.5], texture_coordinates: [0.0, 1.0] },
        Vertex { position: [-0.5, -0.5], texture_coordinates: [0.0, 0.0] },];
        
        let behavior = glium::uniforms::SamplerBehavior {
            minify_filter: glium::uniforms::MinifySamplerFilter::Nearest,
            magnify_filter: glium::uniforms::MagnifySamplerFilter::Nearest,
            ..Default::default()
        };

        let vertex_buffer = glium::VertexBuffer::new(disp, &shapet).unwrap();
        let indices = glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList);
        let mut texture : glium::texture::Texture2d;
        let mut program : glium::program::Program;
        for tile in rendering.floor_buffer.iter(){
            texture = loadTexture(tile.texture.clone(),disp) ;
            let uniforms = uniform! {
                matrix: [
                [1.0,0.0,0.0,0.0],
                [0.0,1.0,0.0,0.0],
                [0.0,0.0,1.0,0.0],
                [0.0,0.0,0.0,1.0f32],],
                tex: &texture,};
            program = glium::Program::from_source(disp,&loadShader(tile.vert_shader.clone()),&loadShader(tile.frag_shader.clone()),None).unwrap();
            
            self.draw(&vertex_buffer,&indices,&program,
            &uniforms,
            &Default::default()).unwrap();
        }
    }
}
