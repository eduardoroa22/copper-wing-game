use std::error::Error;

const REQUISITOS: &str = "Ala de Cobre no pudo iniciar.\n\n\
Necesita Windows 10 o posterior de 64 bits y una tarjeta gráfica compatible con DirectX 12, \
Vulkan u OpenGL ES 3, con los controladores al día.";

pub fn avisar_de_fallo(titulo: &str, fallo: &dyn Error) {
    let mensaje = redactar(fallo);
    eprintln!("copper-wing: {mensaje}");
    mostrar(titulo, &mensaje);
}

fn redactar(fallo: &dyn Error) -> String {
    format!("{REQUISITOS}\n\nDetalle: {fallo}")
}

#[cfg(windows)]
fn mostrar(titulo: &str, mensaje: &str) {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    const ICONO_DE_ERROR: u32 = 0x10;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            duenio: *mut c_void,
            texto: *const u16,
            titulo: *const u16,
            tipo: u32,
        ) -> i32;
    }

    let titulo = en_utf16(titulo);
    let mensaje = en_utf16(mensaje);
    unsafe {
        MessageBoxW(
            null_mut(),
            mensaje.as_ptr(),
            titulo.as_ptr(),
            ICONO_DE_ERROR,
        );
    }
}

#[cfg(not(windows))]
fn mostrar(_titulo: &str, _mensaje: &str) {}

#[cfg(windows)]
fn en_utf16(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod pruebas {
    use super::redactar;

    #[test]
    fn el_aviso_explica_los_requisitos_y_el_detalle() {
        let fallo = std::io::Error::other("sin tarjeta");
        let mensaje = redactar(&fallo);
        assert!(mensaje.contains("Windows 10"));
        assert!(mensaje.ends_with("sin tarjeta"));
    }
}
