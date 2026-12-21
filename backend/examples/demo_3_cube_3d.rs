use backend::render::obj_reader::read_obj;

fn main() {
    let mesh = read_obj("backend/assets/models/cube.obj");

    println!("{} vertices", mesh.vertices.len());
    for vertix in mesh.vertices{
        println!("{:?}", vertix);
    }
    
    println!("{} faces", mesh.faces.len());
    for face in mesh.faces{
        println!("{:?}", face);
    }
}