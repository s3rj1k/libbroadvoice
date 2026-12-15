// C library and maths library functions used by the codec. They are called
// directly (not through the C3 standard library) so results stay bit-exact
// with the C implementation.
module broadvoice;

extern fn double cos(double x);
extern fn double acos(double x);
extern fn double log(double x);
extern fn double exp(double x);
extern fn double pow(double x, double y);
extern fn double sqrt(double x);
extern fn double fabs(double x);
extern fn double ceil(double x);
extern fn int abs(int x);
extern fn void* malloc(usz size);
extern fn void free(void* ptr);
extern fn int printf(char* format, ...);

alias Float = double;
