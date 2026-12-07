#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""Uda-Welcome
"""

import pygtk
pygtk.require('2.0')

import sys, os, os.path
import gtk, gobject
import pygst
pygst.require("0.10")
import gst

from commands import getoutput

import gtk.glade
from xml.dom import minidom

PACKAGE='uda-welcome'
PATH='/usr/share/'+PACKAGE

class Welcome:
	def __init__ (self):
		
		self.glade = gtk.glade.XML('%s/glade/uda-welcome.glade' % PATH)
		
		self.xmldoc = minidom.parse('%s/data/configuration.xml' % PATH)
		
		for widget in self.glade.get_widget_prefix(""):
			setattr(self, widget.get_name(), widget)
			if isinstance(widget, gtk.Label):
				widget.set_property('can-focus', False)
		
		self.glade.signal_autoconnect(self)
		
		self.mensaje.set_title(" ")

		self.mensaje.set_icon_from_file('%s/images/start-here.png' % PATH)

		self.data = self.read_data()
		
		(id, codename, release) = self.release()
		
		self.mensaje.set_title("Bienvenidos a %s %s \"%s\"" % (id, release, codename))

		self.logo.set_from_file("%s/images/logo.png" % PATH)

		self.imagen = gtk.Image()
		self.imagen.set_size_request(370, 280)
		
		self.text.set_text(self.data[0])
		self.update_data(0)

		self.mensaje.show_all()

		self.player = gst.element_factory_make("playbin", "player")
		bus = self.player.get_bus()
		bus.add_signal_watch()
		bus.enable_sync_message_emission()
		bus.connect('message', self.on_message)
		bus.connect('sync-message::element', self.on_sync_message)
		self.player.set_property('uri', "file://%s/video/%s" % (PATH, self.data[1]))

	def run (self):
		gtk.main()

	def release (self):
		data = getoutput('lsb_release -a').split(':')
		id = data[1].split()[0].strip()
		release = data[3].split()[0].strip()
		codename = data[4].strip()
                codename = codename[0].upper() + codename [1:]

		return (id, codename, release)

#================
# Callbacks
#================

	def on_message(self, bus, message):
	    t = message.type
	    if t == gst.MESSAGE_EOS:
			self.player.set_state(gst.STATE_NULL)
	    elif t == gst.MESSAGE_ERROR:
			self.player.set_state(gst.STATE_NULL)

	def on_sync_message(self, bus, message):
		if message.structure is None:
			return
		message_name = message.structure.get_name()
		if message_name == 'prepare-xwindow-id':
		    imagesink = message.src
		    imagesink.set_property('force-aspect-ratio', True)
		    imagesink.set_xwindow_id(self.video.window.xid)
	
	def on_play_clicked (self, widget):
		if widget.get_label() == "gtk-media-play":
			self.player.set_state(gst.STATE_PLAYING)
			widget.set_label("gtk-media-pause")
		else:
			widget.set_label("gtk-media-play")
			self.player.set_state(gst.STATE_PAUSED)

	def on_adelante_clicked (self, widget):
		self.update_data(2)

	def on_atras_clicked (self, widget):
		self.update_data(-2)

	def on_mensaje_delete_event (self, widget, event):
		self.on_mensaje_destroy_event(widget)

	def on_mensaje_destroy_event(self, widget):
		self.exit()

	def exit (self):
		if not self.checkbutton1.get_active():
                        os.system("rm ~/.config/autostart/uda-welcome.desktop")
		gtk.main_quit()
	

#===========
# XML
#===========

	def update_data (self, next):
		format = ['ogg', 'mp4', 'avi']
		index = self.data.index(self.text.get_text())
		# FIXME Too many comparisions

		if hasattr(self, "play"):
			if self.play.get_label() == "gtk-media-pause":
				self.play.set_label("gtk-media-play")
				self.player.set_state(gst.STATE_NULL)

		# First
		if index == 0:
			self.atras.set_sensitive(True)
		
		# Last
		if index == len(self.data)-2:
			self.adelante.set_sensitive(True)

		# Update text

		index += next
		self.text.set_text(self.data[index])
		
		if self.data[index+1][-3:] in format:
			# Is a video
			if hasattr(self, "play"):
				self.play.set_sensitive(True)
			self.vbox4.remove(self.imagen)
			self.vbox4.add(self.main_video)
			self.vbox4.reorder_child(self.main_video, 0)
			self.player.set_property('uri', "file://%s/video/%s" % (PATH, self.data[index+1]))
			self.vbox4.set_spacing(9)
			self.mensaje.show_all()
		else:
			# Is an image
			if hasattr(self, "play"):
				self.play.set_sensitive(False)
			self.vbox4.remove(self.main_video)
			self.vbox4.add(self.imagen)
			self.vbox4.reorder_child(self.imagen, 0)
			self.vbox4.set_spacing(8)
			self.imagen.set_from_file("%s/images/%s" % (PATH, self.data[index+1]))
			self.mensaje.show_all()

		# Penultimate
		if index == len(self.data)-2:
			self.adelante.set_sensitive(False)
		
		# Second
		if index == 0:
			self.atras.set_sensitive(False)

	def read_data (self):
		parse_xml = []
		parse_text = "\t"

		for page in self.xmldoc.getElementsByTagName('page'):
			for text in page.getElementsByTagName('text'):
				for para in text.getElementsByTagName('paragraph'):
					parse_text += para.firstChild.data + "\n\n\t"
				parse_xml.append(parse_text)
				parse_text = "\t"
			for data in page.getElementsByTagName('data'):
				parse_xml.append(data.firstChild.toxml())

		return parse_xml


if __name__=='__main__':
	inicio = Welcome()
	gtk.gdk.threads_init()
	inicio.run()
