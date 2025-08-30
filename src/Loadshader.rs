use glium::Surface;
use std::fs;



#[derive(Default,Clone)]
pub struct tile{
    pub pos : (u32,u32),
    pub texture_index:  usize,
    pub ntexture_index:  usize,
    pub vert_shader_index : usize,
    pub frag_shader_index :  usize,

}

#[derive(Default,Clone)]
pub struct chunk{
    pub pos : (i32,i32),
    pub tiles : Vec<Vec<tile>>,
}   

pub trait Chunk{
 fn new(pos : (i32,i32),otile : &tile) -> Self;
 fn fill(&mut self,otile : &tile);
}

impl Chunk for chunk {
     fn new(pos : (i32,i32),otile : &tile) -> Self{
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

    /*fn bake_texture(&mut self){
        for i in 0..4{
            for j in 0..4{
                self.texture_buffer.push(self.tiles[i][j]);
            }
        }
    }*/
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


#[derive(Copy, Clone)]
pub struct Vertex {
    position: [f32; 2],
    texture_coordinates: [f32; 2],
}
implement_vertex!(Vertex, position,texture_coordinates);

#[derive(Copy, Clone)]
struct Attr {
    world_matrix: [[f32; 4]; 4],
}
glium::implement_vertex!(Attr, world_matrix);

pub struct scene{
    pub world : Vec<chunk>,
    pub floor_buffer : Vec<tile>,
    pub light : ([f32;2],[f32;3]),
    pub camera : ([f32;2],f32),
    pub texture_index : Vec<glium::texture::Texture2d>,
    pub shader_index : Vec<String>,
}

impl scene{
    pub fn addTexture(&mut self,texture_name : String,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>) -> usize{
        self.texture_index.push(loadTexture(texture_name,disp));
        self.texture_index.len()-1
    }

    pub fn addshader(&mut self,shader_name : String) -> usize{
        self.shader_index.push(loadShader(shader_name));
        self.shader_index.len()-1
    }


    pub fn addChunk(&mut self, chunk :  & chunk){
        for i in 0..4{
            for j in 0..4{
                self.floor_buffer.push(chunk.tiles[j][i].clone());
            }
        }
    }
}


pub trait drawen{
 fn render_scene(&mut self,target_scene : &scene,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>);
}

fn view_matrix(camera : ([f32;2],f32), frame_dim : (u32,u32),pos : (f32,f32)) -> [[f32;4];4]{
    let frameratio = (frame_dim.1 as f32/frame_dim.0 as f32);
    let size = camera.1;
    [[frameratio/size,0.0,0.0,0.0],
     [0.0,1.0/size,0.0,0.0],
     [0.0,0.0,1.0,0.0],
    [0.0,0.0,0.0,1.0f32],]
}

fn loadTexture(tex_name : String, display : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>) 
-> glium::texture::Texture2d{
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

/*fn add_quad(&mut vertex_buffer : Vec){
        vertex_buffer.push(Vec<Vertex> = vec![
        Vertex { position: [-0.5, -0.5], texture_coordinates: [0.0, 0.0] },
        Vertex { position: [ 0.5, -0.5], texture_coordinates: [1.0, 0.0] },
        Vertex { position: [ 0.5,  0.5], texture_coordinates: [1.0, 1.0] },

        Vertex { position: [ 0.5,  0.5], texture_coordinates: [1.0, 1.0] },
        Vertex { position: [-0.5,  0.5], texture_coordinates: [0.0, 1.0] },
        Vertex { position: [-0.5, -0.5], texture_coordinates: [0.0, 0.0] },]);
}*/

impl drawen for glium::Frame{

    fn render_scene(&mut self,target_scene : &scene,disp : &mut glium::backend::glutin::Display<glutin::surface::WindowSurface>){
        let shapet : Vec<Vertex> = vec![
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
        let mut texture : &glium::texture::Texture2d;
        let mut ntexture : &glium::texture::Texture2d;
        let mut program : glium::program::Program;

        let light = target_scene.light;

        for chunk in target_scene.world.iter(){
            for i in chunk.tiles.iter(){
                for tile in i.iter(){
            texture = &target_scene.texture_index[tile.texture_index];
            ntexture = &target_scene.texture_index[tile.ntexture_index];
            let frame_dim = self.get_dimensions();
            let s : f32 = 5.0;
            let frameratio = (frame_dim.1 as f32/frame_dim.0 as f32);
            let pos = (chunk.pos.0 as f32*4.0+tile.pos.0 as f32
                      ,chunk.pos.1 as f32*4.0+tile.pos.1 as f32);

            let uniforms = uniform! {
                matrix: view_matrix(target_scene.camera,self.get_dimensions(),pos),
                matrixPos :     [[1.0,0.0,0.0,pos.0 *(frameratio/s)],
                                [0.0,1.0,0.0,pos.1/s],
                                [0.0,0.0,1.0,0.0],
                                [0.0,0.0,0.0,1.0f32],],
                tex: glium::uniforms::Sampler(texture,behavior),
                ntex: glium::uniforms::Sampler(ntexture,behavior),
                u_light: light.0,
                u_light_color: light.1,
                pos:[pos.0,pos.1],};
            program = glium::Program::from_source(disp,&target_scene.shader_index[tile.vert_shader_index],
                                                       &target_scene.shader_index[tile.frag_shader_index],None).unwrap();
            
            self.draw(&vertex_buffer,&indices,&program,
            &uniforms,
            &Default::default()).unwrap();
            }
            }
        }
    }
}
